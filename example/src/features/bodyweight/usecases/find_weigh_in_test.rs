use super::*;
use crate::features::bodyweight::adapters::sqlite_weigh_in_repo::{SqliteWeighInRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn find_weigh_in_finds_the_persons_own() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();

    let found = find_weigh_in(&SqliteWeighInRepo::new(pool.clone()), &user.id, stored.id).await;

    assert_eq!(found.unwrap(), Some(stored));
}

#[tokio::test]
async fn find_weigh_in_of_another_person_is_none() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();

    let found = find_weigh_in(
        &SqliteWeighInRepo::new(pool.clone()),
        &UserId::new(),
        stored.id,
    )
    .await;

    assert_eq!(found.unwrap(), None);
}
