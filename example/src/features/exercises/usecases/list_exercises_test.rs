use super::*;
use crate::features::exercises::adapters::sqlite_exercise_repo::SqliteExerciseRepo;
use crate::shared::clock::{Clock, FixedClock};
use crate::shared::{db, test};

#[tokio::test]
async fn list_exercises_works() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let squat = Exercise::new(user.id, "Back squat", FixedClock::default().now()).unwrap();
    repo.insert(&user.id, &squat).await.unwrap();

    let result = list_exercises(&repo, &user.id, ListExercisesInput {}).await;

    assert_eq!(result.unwrap(), vec![squat]);
}
