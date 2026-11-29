use super::*;
use crate::features::tasks::adapters::sqlite_task_repo::{SqliteTaskRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn find_task_finds_the_persons_own() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();

    let found = find_task(&SqliteTaskRepo::new(pool.clone()), &user.id, stored.id).await;

    assert_eq!(found.unwrap(), Some(stored));
}

#[tokio::test]
async fn find_task_of_another_person_is_none() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();

    let found = find_task(
        &SqliteTaskRepo::new(pool.clone()),
        &UserId::new(),
        stored.id,
    )
    .await;

    assert_eq!(found.unwrap(), None);
}
