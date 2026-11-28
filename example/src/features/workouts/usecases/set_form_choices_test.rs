use super::*;
use crate::features::exercises::adapters::sqlite_exercise_repo::SqliteExerciseRepo;
use crate::features::workouts::adapters::sqlite_workout_repo::SqliteWorkoutRepo;
use crate::shared::{db, test};

#[tokio::test]
async fn set_form_choices_answers_for_the_person() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;

    let choices = set_form_choices(
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &user.id,
    )
    .await;

    assert!(choices.is_ok(), "{choices:?}");
}

/// Another person's sets never show among the choices.
#[tokio::test]
async fn set_form_choices_offer_only_the_persons_own_workout() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let mine = crate::features::workouts::adapters::sqlite_workout_repo::sample(&pool, &user.id)
        .await
        .unwrap();
    let theirs =
        crate::features::workouts::adapters::sqlite_workout_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();

    let choices = set_form_choices(
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &user.id,
    )
    .await
    .unwrap();

    assert_eq!(choices.workout.label_of(mine.id), mine.label());
    assert_eq!(choices.workout.label_of(theirs.id), "");
    assert_eq!(choices.workout.all().len(), 1);
}

/// Another person's sets never show among the choices.
#[tokio::test]
async fn set_form_choices_offer_only_the_persons_own_exercise() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let mine = crate::features::exercises::adapters::sqlite_exercise_repo::sample(&pool, &user.id)
        .await
        .unwrap();
    let theirs =
        crate::features::exercises::adapters::sqlite_exercise_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();

    let choices = set_form_choices(
        &SqliteWorkoutRepo::new(pool.clone()),
        &SqliteExerciseRepo::new(pool.clone()),
        &user.id,
    )
    .await
    .unwrap();

    assert_eq!(choices.exercise.label_of(mine.id), mine.label());
    assert_eq!(choices.exercise.label_of(theirs.id), "");
    assert_eq!(choices.exercise.all().len(), 1);
}
