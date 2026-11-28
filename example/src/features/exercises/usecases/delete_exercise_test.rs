use super::*;
use crate::features::exercises::adapters::sqlite_exercise_repo::{SqliteExerciseRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn delete_exercise_removes_it() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    delete_exercise(&repo, &user.id, stored.id).await.unwrap();

    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), None);
}

#[tokio::test]
async fn delete_exercise_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let deleted = delete_exercise(&repo, &UserId::new(), stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteExerciseError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
