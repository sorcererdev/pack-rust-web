use super::*;
use crate::features::projects::adapters::sqlite_project_repo::{SqliteProjectRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn delete_project_removes_it() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteProjectRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    delete_project(&repo, &user.id, stored.id).await.unwrap();

    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), None);
}

#[tokio::test]
async fn delete_project_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteProjectRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let deleted = delete_project(&repo, &UserId::new(), stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteProjectError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}

/// A row of another table that names it, with no `ON DELETE CASCADE`, keeps it.
#[tokio::test]
async fn delete_project_that_other_rows_name_is_in_use() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteProjectRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    test::a_row_naming(&pool, "projects", &stored.id.to_string()).await;

    let deleted = delete_project(&repo, &user.id, stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteProjectError::InUse)),
        "{deleted:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
