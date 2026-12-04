use sqlx::SqlitePool;

use super::*;
use crate::features::projects::adapters::sqlite_milestone_repo::{SqliteMilestoneRepo, sample};
use crate::features::projects::adapters::sqlite_project_repo::SqliteProjectRepo;
use crate::shared::clock::{Clock, FixedClock};
use crate::shared::{db, test};

/// The input of a sample milestone whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for another row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> MilestoneInput {
    let template = sample(pool, user).await.unwrap();
    SqliteMilestoneRepo::new(pool.clone())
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
async fn update_milestone_changes_its_fields() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteMilestoneRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    let input = an_input(&pool, &user.id).await;

    let updated = update_milestone(
        &repo,
        &SqliteProjectRepo::new(pool.clone()),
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
async fn update_milestone_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteMilestoneRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let updated = update_milestone(
        &repo,
        &SqliteProjectRepo::new(pool.clone()),
        &later(),
        &UserId::new(),
        stored.id,
        stored.as_input(),
    )
    .await;

    assert!(
        matches!(updated, Err(UpdateMilestoneError::NotFound)),
        "{updated:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}

/// Another person's project is refused like a typo, and the row stays as it was.
#[tokio::test]
async fn update_milestone_refuses_another_persons_project() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let theirs =
        crate::features::projects::adapters::sqlite_project_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();
    let repo = SqliteMilestoneRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    let mut input = stored.as_input();
    input.project_id = theirs.id;

    let updated = update_milestone(
        &repo,
        &SqliteProjectRepo::new(pool.clone()),
        &later(),
        &user.id,
        stored.id,
        input,
    )
    .await;

    let Err(UpdateMilestoneError::Invalid(errors)) = updated else {
        panic!("{updated:?}");
    };
    assert_eq!(
        errors.for_field("project_id"),
        [crate::shared::form::NOT_YOURS]
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
