use super::*;
use crate::features::workouts::adapters::sqlite_workout_repo::{SqliteWorkoutRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn list_workouts_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let first = sample(&pool, &user.id).await.unwrap();
    let second = sample(&pool, &user.id).await.unwrap();

    let listing = list_workouts(
        &SqliteWorkoutRepo::new(pool.clone()),
        &user.id,
        PageNumber::first(),
    )
    .await
    .unwrap();

    assert_eq!(listing.rows, vec![second, first]);
    assert!(!listing.has_next);
}
