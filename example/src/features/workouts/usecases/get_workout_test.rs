use super::*;
use crate::features::workouts::adapters::sqlite_workout_repo::{SqliteWorkoutRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn get_workout_finds_the_persons_workout() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();
    let input = GetWorkoutInput { id: stored.id };

    let result = get_workout(&SqliteWorkoutRepo::new(pool.clone()), &user.id, input).await;

    assert_eq!(result.unwrap(), stored);
}

#[tokio::test]
async fn another_persons_workout_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();
    let input = GetWorkoutInput { id: stored.id };

    let result = get_workout(&SqliteWorkoutRepo::new(pool.clone()), &UserId::new(), input).await;

    assert!(
        matches!(result, Err(GetWorkoutError::NotFound)),
        "{result:?}"
    );
}
