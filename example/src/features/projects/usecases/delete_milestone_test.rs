use super::*;
use crate::features::projects::adapters::sqlite_milestone_repo::{SqliteMilestoneRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn delete_milestone_removes_it() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteMilestoneRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    delete_milestone(&repo, &user.id, stored.id).await.unwrap();

    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), None);
}

#[tokio::test]
async fn delete_milestone_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteMilestoneRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let deleted = delete_milestone(&repo, &UserId::new(), stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteMilestoneError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
