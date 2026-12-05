use super::*;
use crate::shared::{db, test};

#[tokio::test]
async fn a_saved_checklist_reads_back_whole() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteChecklistRepo::new(pool.clone());
    let checklist = unsaved_sample(&pool, &user.id).await.unwrap();

    repo.save(&checklist).await.unwrap();

    assert_eq!(
        repo.find(&checklist.id).await.unwrap(),
        Some(checklist.clone())
    );
    // A migration may seed the table, so the list holds other rows too: this one is in it.
    assert!(repo.list().await.unwrap().contains(&checklist));
}

#[tokio::test]
async fn saving_again_replaces_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteChecklistRepo::new(pool.clone());
    let checklist = stored_sample(&pool, &user.id).await.unwrap();
    let smaller = with_last_items_removed(&checklist).unwrap();

    repo.save(&smaller).await.unwrap();

    assert_eq!(repo.find(&checklist.id).await.unwrap(), Some(smaller));
}

/// The last row a save adds points at a parent that is not there, so the save fails after the
/// root's row is written and the parts' rows removed: the transaction puts them all back.
#[tokio::test]
async fn a_save_that_fails_halfway_leaves_the_stored_checklist_whole() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteChecklistRepo::new(pool.clone());
    let checklist = stored_sample(&pool, &user.id).await.unwrap();
    let mut rows = to_rows(&checklist);
    rows.actions.last_mut().unwrap().section_id =
        crate::features::checklists::domain::checklist::SectionId::new();

    let saved = repo.save_rows(&rows).await;

    assert!(saved.is_err(), "{saved:?}");
    assert_eq!(repo.find(&checklist.id).await.unwrap(), Some(checklist));
}

/// A part's own id is kept once in its table, across every checklist: a copy under a new
/// id that keeps the parts' ids is refused while the first is stored.
#[tokio::test]
async fn a_part_kept_in_another_checklist_is_refused() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteChecklistRepo::new(pool.clone());
    let checklist = stored_sample(&pool, &user.id).await.unwrap();
    let copy = copy_with_a_new_id(&checklist).unwrap();

    let saved = repo.save(&copy).await;

    if crate::features::checklists::adapters::memory_checklist_repo::own_part_ids(&checklist)
        .is_empty()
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
async fn deleting_a_checklist_deletes_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteChecklistRepo::new(pool.clone());
    let before_checklists = rows_in(&pool, "checklists").await;
    let before_sections = rows_in(&pool, "sections").await;
    let before_section_keywords = rows_in(&pool, "section_keywords").await;
    let before_actions = rows_in(&pool, "actions").await;
    let checklist = stored_sample(&pool, &user.id).await.unwrap();

    assert!(repo.delete(&checklist.id).await.unwrap());

    assert_eq!(repo.find(&checklist.id).await.unwrap(), None);
    assert_eq!(
        rows_in(&pool, "checklists").await,
        before_checklists,
        "checklists"
    );
    assert_eq!(
        rows_in(&pool, "sections").await,
        before_sections,
        "sections"
    );
    assert_eq!(
        rows_in(&pool, "section_keywords").await,
        before_section_keywords,
        "section_keywords"
    );
    assert_eq!(rows_in(&pool, "actions").await, before_actions, "actions");
}

#[tokio::test]
async fn the_list_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteChecklistRepo::new(pool.clone());
    let first = stored_sample(&pool, &user.id).await.unwrap();
    let second = stored_sample(&pool, &user.id).await.unwrap();

    let made_here: Vec<_> = repo
        .list()
        .await
        .unwrap()
        .into_iter()
        .filter(|stored| stored.id == first.id || stored.id == second.id)
        .collect();

    assert_eq!(made_here, vec![second, first]);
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
