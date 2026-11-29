use sqlx::SqlitePool;

use super::*;
use crate::features::projects::adapters::sqlite_milestone_repo::{SqliteMilestoneRepo, sample};
use crate::features::projects::adapters::sqlite_project_repo::SqliteProjectRepo;
use crate::shared::clock::FixedClock;
use crate::shared::{db, test};

/// The input of a sample milestone whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for a new row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> MilestoneInput {
    let template = sample(pool, user).await.unwrap();
    SqliteMilestoneRepo::new(pool.clone())
        .delete(user, template.id)
        .await
        .unwrap();
    template.as_input()
}

/// `create_milestone` for `user`, with every repository it takes over `pool`.
async fn created(
    pool: &SqlitePool,
    user: &UserId,
    input: MilestoneInput,
) -> Result<Milestone, CreateMilestoneError> {
    create_milestone(
        &SqliteMilestoneRepo::new(pool.clone()),
        &SqliteProjectRepo::new(pool.clone()),
        &FixedClock::default(),
        user,
        input,
    )
    .await
}

#[tokio::test]
async fn create_milestone_keeps_it_for_the_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteMilestoneRepo::new(pool.clone());
    let input = an_input(&pool, &user.id).await;

    let created = created(&pool, &user.id, input.clone()).await.unwrap();

    assert_eq!(created.as_input(), input);
    assert_eq!(repo.get(&user.id, created.id).await.unwrap(), Some(created));
}

/// Another person's project is refused like a typo, and nothing is stored.
#[tokio::test]
async fn create_milestone_refuses_another_persons_project() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let theirs =
        crate::features::projects::adapters::sqlite_project_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();
    let repo = SqliteMilestoneRepo::new(pool.clone());
    let mut input = an_input(&pool, &user.id).await;
    input.project_id = theirs.id;

    let created = created(&pool, &user.id, input).await;

    let Err(CreateMilestoneError::Invalid(errors)) = created else {
        panic!("{created:?}");
    };
    assert_eq!(
        errors.for_field("project_id"),
        [crate::shared::form::NOT_YOURS]
    );
    assert_eq!(repo.list(&user.id, 10, 0).await.unwrap(), vec![]);
}
