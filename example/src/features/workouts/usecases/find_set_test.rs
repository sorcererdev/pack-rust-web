use super::*;
use crate::features::workouts::adapters::sqlite_set_repo::{SqliteSetRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn find_set_finds_the_persons_own() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();

    let found = find_set(&SqliteSetRepo::new(pool.clone()), &user.id, stored.id).await;

    assert_eq!(found.unwrap(), Some(stored));
}

#[tokio::test]
async fn find_set_of_another_person_is_none() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();

    let found = find_set(&SqliteSetRepo::new(pool.clone()), &UserId::new(), stored.id).await;

    assert_eq!(found.unwrap(), None);
}
