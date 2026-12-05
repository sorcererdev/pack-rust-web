use super::*;
use crate::shared::{db, test};

#[tokio::test]
async fn a_saved_workout_reads_back_whole() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let workout = unsaved_sample(&pool, &user.id).await.unwrap();

    repo.save(&workout).await.unwrap();

    assert_eq!(
        repo.find(&user.id, &workout.id).await.unwrap(),
        Some(workout.clone())
    );
    // A migration may seed the table, so the list holds other rows too: this one is in it.
    assert!(repo.list(&user.id).await.unwrap().contains(&workout));
}

#[tokio::test]
async fn saving_again_replaces_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let workout = stored_sample(&pool, &user.id).await.unwrap();
    let smaller = with_last_items_removed(&workout).unwrap();

    repo.save(&smaller).await.unwrap();

    assert_eq!(
        repo.find(&user.id, &workout.id).await.unwrap(),
        Some(smaller)
    );
}

/// The last row a save adds points at a parent that is not there, so the save fails after the
/// root's row is written and the parts' rows removed: the transaction puts them all back.
#[tokio::test]
async fn a_save_that_fails_halfway_leaves_the_stored_workout_whole() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let workout = stored_sample(&pool, &user.id).await.unwrap();
    let mut rows = to_rows(&workout);
    rows.sets.last_mut().unwrap().entry_id =
        crate::features::workouts::domain::workout::EntryId::new();

    let saved = repo.save_rows(&rows).await;

    assert!(saved.is_err(), "{saved:?}");
    assert_eq!(
        repo.find(&user.id, &workout.id).await.unwrap(),
        Some(workout)
    );
}

#[tokio::test]
async fn another_persons_workout_is_out_of_reach() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let workout = stored_sample(&pool, &user.id).await.unwrap();
    let mut rows = to_rows(&workout);
    rows.workouts.owner_id = stranger.id;
    let taken_over = from_rows(rows).unwrap();

    assert_eq!(repo.find(&stranger.id, &workout.id).await.unwrap(), None);
    assert_eq!(repo.list(&stranger.id).await.unwrap(), vec![]);
    assert!(!repo.delete(&stranger.id, &workout.id).await.unwrap());
    assert!(matches!(
        repo.save(&taken_over).await,
        Err(RepoError::Conflict(_))
    ));
    assert_eq!(
        repo.find(&user.id, &workout.id).await.unwrap(),
        Some(workout)
    );
}

/// A part's own id is kept once in its table, across every workout: a copy under a new
/// id that keeps the parts' ids is refused while the first is stored.
#[tokio::test]
async fn a_part_kept_in_another_workout_is_refused() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let workout = stored_sample(&pool, &user.id).await.unwrap();
    let copy = copy_with_a_new_id(&workout).unwrap();

    let saved = repo.save(&copy).await;

    if crate::features::workouts::adapters::memory_workout_repo::own_part_ids(&workout).is_empty() {
        assert!(saved.is_ok(), "{saved:?}");
    } else {
        assert!(
            matches!(&saved, Err(RepoError::Conflict(columns)) if columns == &["id"]),
            "{saved:?}"
        );
    }
}

#[tokio::test]
async fn deleting_a_workout_deletes_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let before_workouts = rows_in(&pool, "workouts").await;
    let before_entries = rows_in(&pool, "entries").await;
    let before_sets = rows_in(&pool, "sets").await;
    let workout = stored_sample(&pool, &user.id).await.unwrap();

    assert!(repo.delete(&user.id, &workout.id).await.unwrap());

    assert_eq!(repo.find(&user.id, &workout.id).await.unwrap(), None);
    assert_eq!(
        rows_in(&pool, "workouts").await,
        before_workouts,
        "workouts"
    );
    assert_eq!(rows_in(&pool, "entries").await, before_entries, "entries");
    assert_eq!(rows_in(&pool, "sets").await, before_sets, "sets");
}

#[tokio::test]
async fn the_list_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let first = stored_sample(&pool, &user.id).await.unwrap();
    let second = stored_sample(&pool, &user.id).await.unwrap();

    let made_here: Vec<_> = repo
        .list(&user.id)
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
