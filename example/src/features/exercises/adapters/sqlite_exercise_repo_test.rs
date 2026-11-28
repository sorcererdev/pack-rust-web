use super::*;
use crate::shared::clock::{Clock, FixedClock};
use crate::shared::{db, test};

#[tokio::test]
async fn an_exercise_reads_back_for_its_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool);
    let squat = Exercise::new(user.id, "Back squat", FixedClock::default().now()).unwrap();

    repo.insert(&user.id, &squat).await.unwrap();

    assert_eq!(repo.list(&user.id).await.unwrap(), vec![squat]);
}

#[tokio::test]
async fn another_users_exercises_are_not_listed() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool);
    let squat = Exercise::new(user.id, "Back squat", FixedClock::default().now()).unwrap();
    repo.insert(&user.id, &squat).await.unwrap();

    assert_eq!(repo.list(&UserId::new()).await.unwrap(), vec![]);
}
