use super::*;
use crate::features::workouts::adapters::sqlite_workout_repo::{SqliteWorkoutRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn find_workout_finds_the_persons_own() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();

    let found = find_workout(&SqliteWorkoutRepo::new(pool.clone()), &user.id, stored.id).await;

    assert_eq!(found.unwrap(), Some(stored));
}

#[tokio::test]
async fn find_workout_of_another_person_is_none() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();

    let found = find_workout(
        &SqliteWorkoutRepo::new(pool.clone()),
        &UserId::new(),
        stored.id,
    )
    .await;

    assert_eq!(found.unwrap(), None);
}
