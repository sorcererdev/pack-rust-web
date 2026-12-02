use super::*;
use crate::features::checklists::adapters::checklist_rows::{
    copy_with_a_new_id, full_sample, with_last_items_removed,
};

/// `full_sample` over fresh ids: nothing is stored here, so nothing it points at
/// needs to be.
fn a_full_sample() -> Checklist {
    full_sample(
        crate::features::tags::domain::tag::TagId::new(),
        crate::features::tags::domain::tag::TagId::new(),
    )
}

#[tokio::test]
async fn a_saved_checklist_reads_back_and_is_replaced_whole() {
    let repo = MemoryChecklistRepo::default();
    let checklist = a_full_sample();
    let smaller = with_last_items_removed(&checklist).unwrap();

    repo.save(&checklist).await.unwrap();
    repo.save(&smaller).await.unwrap();

    assert_eq!(
        repo.find(&checklist.id).await.unwrap(),
        Some(smaller.clone())
    );
    assert_eq!(repo.list().await.unwrap(), vec![smaller]);
    assert!(repo.delete(&checklist.id).await.unwrap());
    assert_eq!(repo.find(&checklist.id).await.unwrap(), None);
}

#[tokio::test]
async fn a_kept_sample_is_found() {
    let repo = MemoryChecklistRepo::default();

    let kept = repo.keep_a_sample();

    assert_eq!(repo.find(&kept.id).await.unwrap(), Some(kept));
}

/// SQLite keeps a part's own id once across every checklist; the memory repository does too.
#[tokio::test]
async fn a_part_kept_in_another_checklist_is_refused() {
    let repo = MemoryChecklistRepo::default();
    let checklist = a_full_sample();
    let copy = copy_with_a_new_id(&checklist).unwrap();
    repo.save(&checklist).await.unwrap();

    let saved = repo.save(&copy).await;

    if own_part_ids(&checklist).is_empty() {
        assert!(saved.is_ok(), "{saved:?}");
    } else {
        assert!(
            matches!(&saved, Err(RepoError::Conflict(columns)) if columns == &["id"]),
            "{saved:?}"
        );
    }
}
