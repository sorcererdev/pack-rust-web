use super::*;
use crate::features::workouts::adapters::sqlite_workout_repo::{SqliteWorkoutRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn delete_workout_removes_it() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    delete_workout(&repo, &user.id, stored.id).await.unwrap();

    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), None);
}

#[tokio::test]
async fn delete_workout_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let deleted = delete_workout(&repo, &UserId::new(), stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteWorkoutError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
