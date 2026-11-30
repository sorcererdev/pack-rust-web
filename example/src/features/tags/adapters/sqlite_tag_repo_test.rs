use super::*;
use crate::shared::{db, test};

#[tokio::test]
async fn a_saved_tag_reads_back_whole() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTagRepo::new(pool.clone());
    let tag = unsaved_sample(&pool, &user.id).await.unwrap();

    repo.save(&tag).await.unwrap();

    assert_eq!(repo.find(&tag.id()).await.unwrap(), Some(tag.clone()));
    assert_eq!(repo.list().await.unwrap(), vec![tag]);
}

#[tokio::test]
async fn saving_again_replaces_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTagRepo::new(pool.clone());
    let tag = stored_sample(&pool, &user.id).await.unwrap();
    let smaller = with_last_items_removed(&tag).unwrap();

    repo.save(&smaller).await.unwrap();

    assert_eq!(repo.find(&tag.id()).await.unwrap(), Some(smaller));
}

#[tokio::test]
async fn deleting_a_tag_deletes_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTagRepo::new(pool.clone());
    let tag = stored_sample(&pool, &user.id).await.unwrap();

    assert!(repo.delete(&tag.id()).await.unwrap());

    assert_eq!(repo.find(&tag.id()).await.unwrap(), None);
    assert_eq!(rows_in(&pool, "tags").await, 0, "tags");
}

#[tokio::test]
async fn the_list_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTagRepo::new(pool.clone());
    let first = stored_sample(&pool, &user.id).await.unwrap();
    let second = stored_sample(&pool, &user.id).await.unwrap();

    assert_eq!(repo.list().await.unwrap(), vec![second, first]);
}

/// How many rows the table holds, every person's.
async fn rows_in(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}
