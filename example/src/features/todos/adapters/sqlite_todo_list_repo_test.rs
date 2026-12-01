use super::*;
use crate::shared::{db, test};

#[tokio::test]
async fn a_saved_todo_list_reads_back_whole() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTodoListRepo::new(pool.clone());
    let todo_list = unsaved_sample(&pool, &user.id).await.unwrap();

    repo.save(&todo_list).await.unwrap();

    assert_eq!(
        repo.find(&user.id, &todo_list.id()).await.unwrap(),
        Some(todo_list.clone())
    );
    assert_eq!(repo.list(&user.id).await.unwrap(), vec![todo_list]);
}

#[tokio::test]
async fn saving_again_replaces_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTodoListRepo::new(pool.clone());
    let todo_list = stored_sample(&pool, &user.id).await.unwrap();
    let smaller = with_last_items_removed(&todo_list).unwrap();

    repo.save(&smaller).await.unwrap();

    assert_eq!(
        repo.find(&user.id, &todo_list.id()).await.unwrap(),
        Some(smaller)
    );
}

/// The last row a save adds points at a parent that is not there, so the save fails after the
/// root's row is written and the parts' rows removed: the transaction puts them all back.
#[tokio::test]
async fn a_save_that_fails_halfway_leaves_the_stored_todo_list_whole() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTodoListRepo::new(pool.clone());
    let todo_list = stored_sample(&pool, &user.id).await.unwrap();
    let mut rows = to_rows(&todo_list);
    rows.steps.last_mut().unwrap().item_id =
        crate::features::todos::domain::todo_list::ItemId::new();

    let saved = repo.save_rows(&rows).await;

    assert!(saved.is_err(), "{saved:?}");
    assert_eq!(
        repo.find(&user.id, &todo_list.id()).await.unwrap(),
        Some(todo_list)
    );
}

#[tokio::test]
async fn another_persons_todo_list_is_out_of_reach() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let repo = SqliteTodoListRepo::new(pool.clone());
    let todo_list = stored_sample(&pool, &user.id).await.unwrap();
    let mut rows = to_rows(&todo_list);
    rows.todo_lists.owner_id = stranger.id;
    let taken_over = from_rows(rows).unwrap();

    assert_eq!(
        repo.find(&stranger.id, &todo_list.id()).await.unwrap(),
        None
    );
    assert_eq!(repo.list(&stranger.id).await.unwrap(), vec![]);
    assert!(!repo.delete(&stranger.id, &todo_list.id()).await.unwrap());
    assert!(matches!(
        repo.save(&taken_over).await,
        Err(RepoError::Conflict(_))
    ));
    assert_eq!(
        repo.find(&user.id, &todo_list.id()).await.unwrap(),
        Some(todo_list)
    );
}

/// A part's own id is kept once in its table, across every todo list: a copy under a new
/// id that keeps the parts' ids is refused while the first is stored.
#[tokio::test]
async fn a_part_kept_in_another_todo_list_is_refused() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTodoListRepo::new(pool.clone());
    let todo_list = stored_sample(&pool, &user.id).await.unwrap();
    let copy = copy_with_a_new_id(&todo_list).unwrap();

    let saved = repo.save(&copy).await;

    if crate::features::todos::adapters::memory_todo_list_repo::own_part_ids(&todo_list).is_empty()
    {
        assert!(saved.is_ok(), "{saved:?}");
    } else {
        assert!(
            matches!(&saved, Err(RepoError::Conflict(columns)) if columns == &["id"]),
            "{saved:?}"
        );
    }
}

#[tokio::test]
async fn deleting_a_todo_list_deletes_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTodoListRepo::new(pool.clone());
    let todo_list = stored_sample(&pool, &user.id).await.unwrap();

    assert!(repo.delete(&user.id, &todo_list.id()).await.unwrap());

    assert_eq!(repo.find(&user.id, &todo_list.id()).await.unwrap(), None);
    assert_eq!(rows_in(&pool, "todo_lists").await, 0, "todo_lists");
    assert_eq!(rows_in(&pool, "items").await, 0, "items");
    assert_eq!(rows_in(&pool, "estimates").await, 0, "estimates");
    assert_eq!(rows_in(&pool, "item_labels").await, 0, "item_labels");
    assert_eq!(rows_in(&pool, "steps").await, 0, "steps");
}

#[tokio::test]
async fn the_list_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTodoListRepo::new(pool.clone());
    let first = stored_sample(&pool, &user.id).await.unwrap();
    let second = stored_sample(&pool, &user.id).await.unwrap();

    assert_eq!(repo.list(&user.id).await.unwrap(), vec![second, first]);
}

/// How many rows the table holds, every person's.
async fn rows_in(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*) FROM \"{table}\""
    )))
    .fetch_one(pool)
    .await
    .unwrap()
}
