use super::*;
use crate::features::exercises::adapters::sqlite_exercise_repo::{SqliteExerciseRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn list_exercises_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let first = sample(&pool, &user.id).await.unwrap();
    let second = sample(&pool, &user.id).await.unwrap();

    let listing = list_exercises(
        &SqliteExerciseRepo::new(pool.clone()),
        &user.id,
        PageNumber::first(),
    )
    .await
    .unwrap();

    assert_eq!(listing.rows, vec![second, first]);
    assert!(!listing.has_next);
}
