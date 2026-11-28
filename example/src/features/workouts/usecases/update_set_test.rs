use sqlx::SqlitePool;

use super::*;
use crate::features::exercises::adapters::sqlite_exercise_repo::SqliteExerciseRepo;
use crate::features::workouts::adapters::sqlite_set_repo::{SqliteSetRepo, sample};
use crate::features::workouts::adapters::sqlite_workout_repo::SqliteWorkoutRepo;
use crate::shared::clock::{Clock, FixedClock};
use crate::shared::{db, test};

/// The input of a sample set whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for another row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> SetInput {
    let template = sample(pool, user).await.unwrap();
    SqliteSetRepo::new(pool.clone())
        .delete(user, template.id)
        .await
        .unwrap();
    template.as_input()
}

/// An hour after the sample rows were made.
fn later() -> FixedClock {
    FixedClock(FixedClock::default().now() + time::Duration::hours(1))
}

#[tokio::test]
async fn update_set_changes_its_fields() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteSetRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    let input = an_input(&pool, &user.id).await;

    let updated = update_set(
        &repo,
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &later(),
        &user.id,
        stored.id,
        input.clone(),
    )
    .await
    .unwrap();

    assert_eq!(updated.as_input(), input);
    assert_eq!(updated.updated_at, later().now());
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(updated));
}

#[tokio::test]
async fn update_set_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteSetRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let updated = update_set(
        &repo,
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &later(),
        &UserId::new(),
        stored.id,
        stored.as_input(),
    )
    .await;

    assert!(
        matches!(updated, Err(UpdateSetError::NotFound)),
        "{updated:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}

/// Another person's workout is refused like a typo, and the row stays as it was.
#[tokio::test]
async fn update_set_refuses_another_persons_workout() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let theirs =
        crate::features::workouts::adapters::sqlite_workout_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();
    let repo = SqliteSetRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    let mut input = stored.as_input();
    input.workout_id = theirs.id;

    let updated = update_set(
        &repo,
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &later(),
        &user.id,
        stored.id,
        input,
    )
    .await;

    let Err(UpdateSetError::Invalid(errors)) = updated else {
        panic!("{updated:?}");
    };
    assert_eq!(
        errors.for_field("workout_id"),
        [crate::shared::form::NOT_YOURS]
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}

/// Another person's exercise is refused like a typo, and the row stays as it was.
#[tokio::test]
async fn update_set_refuses_another_persons_exercise() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let theirs =
        crate::features::exercises::adapters::sqlite_exercise_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();
    let repo = SqliteSetRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    let mut input = stored.as_input();
    input.exercise_id = theirs.id;

    let updated = update_set(
        &repo,
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &later(),
        &user.id,
        stored.id,
        input,
    )
    .await;

    let Err(UpdateSetError::Invalid(errors)) = updated else {
        panic!("{updated:?}");
    };
    assert_eq!(
        errors.for_field("exercise_id"),
        [crate::shared::form::NOT_YOURS]
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
