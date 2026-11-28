use sqlx::SqlitePool;

use super::*;
use crate::features::exercises::adapters::sqlite_exercise_repo::{SqliteExerciseRepo, sample};
use crate::shared::clock::FixedClock;
use crate::shared::{db, test};

/// The input of a sample exercise whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for a new row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> ExerciseInput {
    let template = sample(pool, user).await.unwrap();
    SqliteExerciseRepo::new(pool.clone())
        .delete(user, template.id)
        .await
        .unwrap();
    template.as_input()
}

/// `create_exercise` for `user`, with every repository it takes over `pool`.
async fn created(
    pool: &SqlitePool,
    user: &UserId,
    input: ExerciseInput,
) -> Result<Exercise, CreateExerciseError> {
    create_exercise(
        &SqliteExerciseRepo::new(pool.clone()),
        &FixedClock::default(),
        user,
        input,
    )
    .await
}

#[tokio::test]
async fn create_exercise_keeps_it_for_the_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let input = an_input(&pool, &user.id).await;

    let created = created(&pool, &user.id, input.clone()).await.unwrap();

    assert_eq!(created.as_input(), input);
    assert_eq!(repo.get(&user.id, created.id).await.unwrap(), Some(created));
}

/// A person's exercises each have their own name: a second one with the
/// same is refused on it.
#[tokio::test]
async fn create_exercise_refuses_a_name_the_person_has_used() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let taken = sample(&pool, &user.id).await.unwrap().as_input();
    let mut input = an_input(&pool, &user.id).await;
    input.name = taken.name;

    let created = created(&pool, &user.id, input).await;

    let Err(CreateExerciseError::Invalid(errors)) = created else {
        panic!("{created:?}");
    };
    assert_eq!(errors.for_field("name"), [crate::shared::form::TAKEN]);
}

/// Two people may each have a exercise with the same name.
#[tokio::test]
async fn create_exercise_takes_a_name_another_person_has() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let theirs = sample(&pool, &stranger.id).await.unwrap().as_input();
    let mut input = an_input(&pool, &user.id).await;
    input.name = theirs.name;

    let created = created(&pool, &user.id, input).await;

    assert!(created.is_ok(), "{created:?}");
}
