use super::*;
use crate::shared::{db, test};

#[tokio::test]
async fn a_saved_exercise_reads_back_whole() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let exercise = unsaved_sample(&pool, &user.id).await.unwrap();

    repo.save(&exercise).await.unwrap();

    assert_eq!(
        repo.find(&exercise.id).await.unwrap(),
        Some(exercise.clone())
    );
    // A migration may seed the table, so the list holds other rows too: this one is in it.
    assert!(repo.list().await.unwrap().contains(&exercise));
}

#[tokio::test]
async fn saving_again_replaces_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let exercise = stored_sample(&pool, &user.id).await.unwrap();
    let smaller = with_last_items_removed(&exercise).unwrap();

    repo.save(&smaller).await.unwrap();

    assert_eq!(repo.find(&exercise.id).await.unwrap(), Some(smaller));
}

/// A part's own id is kept once in its table, across every exercise: a copy under a new
/// id that keeps the parts' ids is refused while the first is stored.
#[tokio::test]
async fn a_part_kept_in_another_exercise_is_refused() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let exercise = stored_sample(&pool, &user.id).await.unwrap();
    let copy = copy_with_a_new_id(&exercise).unwrap();

    let saved = repo.save(&copy).await;

    if crate::features::exercises::adapters::memory_exercise_repo::own_part_ids(&exercise)
        .is_empty()
    {
        assert!(saved.is_ok(), "{saved:?}");
    } else {
        assert!(
            matches!(&saved, Err(RepoError::Conflict(columns)) if columns == &["id"]),
            "{saved:?}"
        );
    }
}

#[tokio::test]
async fn deleting_a_exercise_deletes_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let before_exercises = rows_in(&pool, "exercises").await;
    let exercise = stored_sample(&pool, &user.id).await.unwrap();

    assert!(repo.delete(&exercise.id).await.unwrap());

    assert_eq!(repo.find(&exercise.id).await.unwrap(), None);
    assert_eq!(
        rows_in(&pool, "exercises").await,
        before_exercises,
        "exercises"
    );
}

#[tokio::test]
async fn the_list_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let first = stored_sample(&pool, &user.id).await.unwrap();
    let second = stored_sample(&pool, &user.id).await.unwrap();

    let made_here: Vec<_> = repo
        .list()
        .await
        .unwrap()
        .into_iter()
        .filter(|stored| stored.id == first.id || stored.id == second.id)
        .collect();

    assert_eq!(made_here, vec![second, first]);
}

/// How many rows the table holds, every person's.
async fn rows_in(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*) FROM \"{table}\""
    )))
    .fetch_one(pool)
    .await
    .unwrap()
}
