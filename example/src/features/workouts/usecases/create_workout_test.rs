use sqlx::SqlitePool;

use super::*;
use crate::features::workouts::adapters::sqlite_workout_repo::{sample, SqliteWorkoutRepo};
use crate::shared::clock::FixedClock;
use crate::shared::{db, test};

/// The input of a sample workout whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for a new row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> WorkoutInput {
    let template = sample(pool, user).await.unwrap();
    SqliteWorkoutRepo::new(pool.clone())
        .delete(user, template.id)
        .await
        .unwrap();
    template.as_input()
}

#[tokio::test]
async fn create_workout_keeps_it_for_the_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWorkoutRepo::new(pool.clone());
    let input = an_input(&pool, &user.id).await;

    let created = create_workout(
        &repo,
        &FixedClock::default(),
        &user.id,
        input.clone(),
    )
    .await
    .unwrap();

    assert_eq!(created.as_input(), input);
    assert_eq!(repo.get(&user.id, created.id).await.unwrap(), Some(created));
}
