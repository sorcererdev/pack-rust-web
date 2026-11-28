use super::*;
use crate::features::workouts::adapters::sqlite_workout_repo::SqliteWorkoutRepo;
use crate::shared::{db, test};

#[tokio::test]
async fn get_workout_works() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let input = GetWorkoutInput {
        todo_field: Default::default(),
    };

    let result = get_workout(&SqliteWorkoutRepo::new(pool.clone()), &user.id, input).await;

    assert!(result.is_ok(), "{result:?}");
}
