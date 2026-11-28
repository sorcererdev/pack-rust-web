use sqlx::SqlitePool;

use super::*;
use crate::features::exercises::adapters::sqlite_exercise_repo::SqliteExerciseRepo;
use crate::features::workouts::adapters::sqlite_set_repo::{SqliteSetRepo, sample};
use crate::features::workouts::adapters::sqlite_workout_repo::SqliteWorkoutRepo;
use crate::shared::clock::FixedClock;
use crate::shared::{db, test};

/// The input of a sample set whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for a new row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> SetInput {
    let template = sample(pool, user).await.unwrap();
    SqliteSetRepo::new(pool.clone())
        .delete(user, template.id)
        .await
        .unwrap();
    template.as_input()
}

#[tokio::test]
async fn create_set_keeps_it_for_the_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteSetRepo::new(pool.clone());
    let input = an_input(&pool, &user.id).await;

    let created = create_set(
        &repo,
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &FixedClock::default(),
        &user.id,
        input.clone(),
    )
    .await
    .unwrap();

    assert_eq!(created.as_input(), input);
    assert_eq!(repo.get(&user.id, created.id).await.unwrap(), Some(created));
}

/// Another person's workout is refused like a typo, and nothing is stored.
#[tokio::test]
async fn create_set_refuses_another_persons_workout() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let theirs =
        crate::features::workouts::adapters::sqlite_workout_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();
    let repo = SqliteSetRepo::new(pool.clone());
    let mut input = an_input(&pool, &user.id).await;
    input.workout_id = theirs.id;

    let created = create_set(
        &repo,
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &FixedClock::default(),
        &user.id,
        input,
    )
    .await;

    let Err(CreateSetError::Invalid(errors)) = created else {
        panic!("{created:?}");
    };
    assert_eq!(
        errors.for_field("workout_id"),
        [crate::shared::form::NOT_YOURS]
    );
    assert_eq!(repo.list(&user.id, 10, 0).await.unwrap(), vec![]);
}

/// Another person's exercise is refused like a typo, and nothing is stored.
#[tokio::test]
async fn create_set_refuses_another_persons_exercise() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let theirs =
        crate::features::exercises::adapters::sqlite_exercise_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();
    let repo = SqliteSetRepo::new(pool.clone());
    let mut input = an_input(&pool, &user.id).await;
    input.exercise_id = theirs.id;

    let created = create_set(
        &repo,
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &FixedClock::default(),
        &user.id,
        input,
    )
    .await;

    let Err(CreateSetError::Invalid(errors)) = created else {
        panic!("{created:?}");
    };
    assert_eq!(
        errors.for_field("exercise_id"),
        [crate::shared::form::NOT_YOURS]
    );
    assert_eq!(repo.list(&user.id, 10, 0).await.unwrap(), vec![]);
}
