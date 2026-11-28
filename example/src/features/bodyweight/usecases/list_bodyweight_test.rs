use super::*;
use crate::features::bodyweight::adapters::sqlite_weigh_in_repo::{SqliteWeighInRepo, sample};
use crate::shared::{db, test};

#[tokio::test]
async fn list_bodyweight_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let first = sample(&pool, &user.id).await.unwrap();
    let second = sample(&pool, &user.id).await.unwrap();

    let listing = list_bodyweight(
        &SqliteWeighInRepo::new(pool.clone()),
        &user.id,
        PageNumber::first(),
    )
    .await
    .unwrap();

    assert_eq!(listing.rows, vec![second, first]);
    assert!(!listing.has_next);
}
