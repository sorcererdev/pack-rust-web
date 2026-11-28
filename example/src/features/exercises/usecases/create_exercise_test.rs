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

#[tokio::test]
async fn create_exercise_keeps_it_for_the_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let input = an_input(&pool, &user.id).await;

    let created = create_exercise(&repo, &FixedClock::default(), &user.id, input.clone())
        .await
        .unwrap();

    assert_eq!(created.as_input(), input);
    assert_eq!(repo.get(&user.id, created.id).await.unwrap(), Some(created));
}

/// Names are unique to each person: a second exercise by the same name is refused on the name.
#[tokio::test]
async fn create_exercise_refuses_a_name_the_person_has_used() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let created = create_exercise(&repo, &FixedClock::default(), &user.id, stored.as_input()).await;

    let Err(CreateExerciseError::Invalid(errors)) = created else {
        panic!("{created:?}");
    };
    assert_eq!(errors.for_field("name"), [NAME_TAKEN]);
}
