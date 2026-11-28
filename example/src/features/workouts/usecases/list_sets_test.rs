use super::*;
use crate::features::workouts::adapters::sqlite_set_repo::{SqliteSetRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn list_sets_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let first = sample(&pool, &user.id).await.unwrap();
    let second = sample(&pool, &user.id).await.unwrap();

    let listing = list_sets(
        &SqliteSetRepo::new(pool.clone()),
        &user.id,
        PageNumber::first(),
    )
    .await
    .unwrap();

    assert_eq!(listing.rows, vec![second, first]);
    assert!(!listing.has_next);
}
