use sqlx::SqlitePool;

use super::*;
use crate::features::projects::adapters::sqlite_project_repo::SqliteProjectRepo;
use crate::features::tasks::adapters::sqlite_task_repo::{SqliteTaskRepo, sample};
use crate::shared::clock::FixedClock;
use crate::shared::{db, test};

/// The input of a sample task whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for a new row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> TaskInput {
    let template = sample(pool, user).await.unwrap();
    SqliteTaskRepo::new(pool.clone())
        .delete(user, template.id)
        .await
        .unwrap();
    template.as_input()
}

/// `create_task` for `user`, with every repository it takes over `pool`.
async fn created(
    pool: &SqlitePool,
    user: &UserId,
    input: TaskInput,
) -> Result<Task, CreateTaskError> {
    create_task(
        &SqliteTaskRepo::new(pool.clone()),
        &SqliteProjectRepo::new(pool.clone()),
        &FixedClock::default(),
        user,
        input,
    )
    .await
}

#[tokio::test]
async fn create_task_keeps_it_for_the_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTaskRepo::new(pool.clone());
    let input = an_input(&pool, &user.id).await;

    let created = created(&pool, &user.id, input.clone()).await.unwrap();

    assert_eq!(created.as_input(), input);
    assert_eq!(repo.get(&user.id, created.id).await.unwrap(), Some(created));
}

/// Another person's project is refused like a typo, and nothing is stored.
#[tokio::test]
async fn create_task_refuses_another_persons_project() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let theirs =
        crate::features::projects::adapters::sqlite_project_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();
    let repo = SqliteTaskRepo::new(pool.clone());
    let mut input = an_input(&pool, &user.id).await;
    input.project_id = theirs.id;

    let created = created(&pool, &user.id, input).await;

    let Err(CreateTaskError::Invalid(errors)) = created else {
        panic!("{created:?}");
    };
    assert_eq!(
        errors.for_field("project_id"),
        [crate::shared::form::NOT_YOURS]
    );
    assert_eq!(repo.list(&user.id, 10, 0).await.unwrap(), vec![]);
}
