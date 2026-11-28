use super::*;
use crate::features::bodyweight::adapters::sqlite_weigh_in_repo::{SqliteWeighInRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn delete_weigh_in_removes_it() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWeighInRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    delete_weigh_in(&repo, &user.id, stored.id).await.unwrap();

    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), None);
}

#[tokio::test]
async fn delete_weigh_in_of_another_person_is_not_found() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWeighInRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    let deleted = delete_weigh_in(&repo, &UserId::new(), stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteWeighInError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}
