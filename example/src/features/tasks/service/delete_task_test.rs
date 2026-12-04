use super::*;
use crate::features::tasks::adapters::sqlite_task_repo::{SqliteTaskRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn delete_task_removes_it() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTaskRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    delete_task(&repo, &user.id, stored.id).await.unwrap();

    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), None);
}

#[tokio::test]
async fn delete_task_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTaskRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let deleted = delete_task(&repo, &UserId::new(), stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteTaskError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}

/// A row of another table that names it, with no `ON DELETE CASCADE`, keeps it.
#[tokio::test]
async fn delete_task_that_other_rows_name_is_in_use() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTaskRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    test::a_row_naming(&pool, "tasks", &stored.id.to_string()).await;

    let deleted = delete_task(&repo, &user.id, stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteTaskError::InUse)),
        "{deleted:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
