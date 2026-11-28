use sqlx::SqlitePool;

use super::*;
use crate::features::bodyweight::adapters::sqlite_weigh_in_repo::{sample, SqliteWeighInRepo};
use crate::shared::clock::{Clock, FixedClock};
use crate::shared::{db, test};

/// The input of a sample weigh in whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for another row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> WeighInInput {
    let template = sample(pool, user).await.unwrap();
    SqliteWeighInRepo::new(pool.clone())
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
async fn update_weigh_in_changes_its_fields() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWeighInRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    let input = an_input(&pool, &user.id).await;

    let updated = update_weigh_in(
        &repo,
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
async fn update_weigh_in_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWeighInRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let updated = update_weigh_in(
        &repo,
        &later(),
        &UserId::new(),
        stored.id,
        stored.as_input(),
    )
    .await;

    assert!(matches!(updated, Err(UpdateWeighInError::NotFound)), "{updated:?}");
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
