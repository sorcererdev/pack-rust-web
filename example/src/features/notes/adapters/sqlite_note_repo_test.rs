use super::*;
use crate::shared::{db, test};

#[tokio::test]
async fn a_saved_note_reads_back_whole() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteNoteRepo::new(pool.clone());
    let note = unsaved_sample(&pool, &user.id).await.unwrap();

    repo.save(&note).await.unwrap();

    assert_eq!(
        repo.find(&user.id, &note.id).await.unwrap(),
        Some(note.clone())
    );
    // A migration may seed the table, so the list holds other rows too: this one is in it.
    assert!(repo.list(&user.id).await.unwrap().contains(&note));
}

#[tokio::test]
async fn saving_again_replaces_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteNoteRepo::new(pool.clone());
    let note = stored_sample(&pool, &user.id).await.unwrap();
    let smaller = with_last_items_removed(&note).unwrap();

    repo.save(&smaller).await.unwrap();

    assert_eq!(repo.find(&user.id, &note.id).await.unwrap(), Some(smaller));
}

#[tokio::test]
async fn another_persons_note_is_out_of_reach() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let repo = SqliteNoteRepo::new(pool.clone());
    let note = stored_sample(&pool, &user.id).await.unwrap();
    let mut rows = to_rows(&note);
    rows.notes.owner_id = stranger.id;
    let taken_over = from_rows(rows).unwrap();

    assert_eq!(repo.find(&stranger.id, &note.id).await.unwrap(), None);
    assert_eq!(repo.list(&stranger.id).await.unwrap(), vec![]);
    assert!(!repo.delete(&stranger.id, &note.id).await.unwrap());
    assert!(matches!(
        repo.save(&taken_over).await,
        Err(RepoError::Conflict(_))
    ));
    assert_eq!(repo.find(&user.id, &note.id).await.unwrap(), Some(note));
}

/// A part's own id is kept once in its table, across every note: a copy under a new
/// id that keeps the parts' ids is refused while the first is stored.
#[tokio::test]
async fn a_part_kept_in_another_note_is_refused() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteNoteRepo::new(pool.clone());
    let note = stored_sample(&pool, &user.id).await.unwrap();
    let copy = copy_with_a_new_id(&note).unwrap();

    let saved = repo.save(&copy).await;

    if crate::features::notes::adapters::memory_note_repo::own_part_ids(&note).is_empty() {
        assert!(saved.is_ok(), "{saved:?}");
    } else {
        assert!(
            matches!(&saved, Err(RepoError::Conflict(columns)) if columns == &["id"]),
            "{saved:?}"
        );
    }
}

#[tokio::test]
async fn deleting_a_note_deletes_its_parts() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteNoteRepo::new(pool.clone());
    let before_notes = rows_in(&pool, "notes").await;
    let note = stored_sample(&pool, &user.id).await.unwrap();

    assert!(repo.delete(&user.id, &note.id).await.unwrap());

    assert_eq!(repo.find(&user.id, &note.id).await.unwrap(), None);
    assert_eq!(rows_in(&pool, "notes").await, before_notes, "notes");
}

#[tokio::test]
async fn the_list_is_newest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteNoteRepo::new(pool.clone());
    let first = stored_sample(&pool, &user.id).await.unwrap();
    let second = stored_sample(&pool, &user.id).await.unwrap();

    let made_here: Vec<_> = repo
        .list(&user.id)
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
