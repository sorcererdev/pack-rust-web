use sqlx::SqlitePool;

use super::*;
use crate::features::exercises::adapters::sqlite_exercise_repo::{SqliteExerciseRepo, sample};
use crate::shared::clock::{Clock, FixedClock};
use crate::shared::{db, test};

/// The input of a sample exercise whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for another row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> ExerciseInput {
    let template = sample(pool, user).await.unwrap();
    SqliteExerciseRepo::new(pool.clone())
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
async fn update_exercise_changes_its_fields() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    let input = an_input(&pool, &user.id).await;

    let updated = update_exercise(&repo, &later(), &user.id, stored.id, input.clone())
        .await
        .unwrap();

    assert_eq!(updated.as_input(), input);
    assert_eq!(updated.updated_at, later().now());
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(updated));
}

#[tokio::test]
async fn update_exercise_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let updated = update_exercise(
        &repo,
        &later(),
        &UserId::new(),
        stored.id,
        stored.as_input(),
    )
    .await;

    assert!(
        matches!(updated, Err(UpdateExerciseError::NotFound)),
        "{updated:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}

/// Changing the name of one of a person's exercises to the name of
/// another is refused on it, and the row stays as it was.
#[tokio::test]
async fn update_exercise_refuses_a_name_the_person_has_used() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let taken = sample(&pool, &user.id).await.unwrap().as_input();
    let stored = sample(&pool, &user.id).await.unwrap();
    let mut input = stored.as_input();
    input.name = taken.name;

    let updated = update_exercise(&repo, &later(), &user.id, stored.id, input).await;

    let Err(UpdateExerciseError::Invalid(errors)) = updated else {
        panic!("{updated:?}");
    };
    assert_eq!(errors.for_field("name"), [crate::shared::form::TAKEN]);
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
