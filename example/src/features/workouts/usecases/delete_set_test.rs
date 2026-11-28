use super::*;
use crate::features::workouts::adapters::sqlite_set_repo::{SqliteSetRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn delete_set_removes_it() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteSetRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    delete_set(&repo, &user.id, stored.id).await.unwrap();

    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), None);
}

#[tokio::test]
async fn delete_set_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteSetRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let deleted = delete_set(&repo, &UserId::new(), stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteSetError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
