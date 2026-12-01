use super::*;
use crate::features::tags::adapters::tag_rows::{
    copy_with_a_new_id, full_sample, with_last_items_removed,
};

/// `full_sample` over fresh ids: nothing is stored here, so nothing it points at
/// needs to be.
fn a_full_sample() -> Tag {
    full_sample()
}

#[tokio::test]
async fn a_saved_tag_reads_back_and_is_replaced_whole() {
    let repo = MemoryTagRepo::default();
    let tag = a_full_sample();
    let smaller = with_last_items_removed(&tag).unwrap();

    repo.save(&tag).await.unwrap();
    repo.save(&smaller).await.unwrap();

    assert_eq!(repo.find(&tag.id()).await.unwrap(), Some(smaller.clone()));
    assert_eq!(repo.list().await.unwrap(), vec![smaller]);
    assert!(repo.delete(&tag.id()).await.unwrap());
    assert_eq!(repo.find(&tag.id()).await.unwrap(), None);
}

#[tokio::test]
async fn a_kept_sample_is_found() {
    let repo = MemoryTagRepo::default();

    let kept = repo.keep_a_sample();

    assert_eq!(repo.find(&kept.id()).await.unwrap(), Some(kept));
}

/// SQLite keeps a part's own id once across every tag; the memory repository does too.
#[tokio::test]
async fn a_part_kept_in_another_tag_is_refused() {
    let repo = MemoryTagRepo::default();
    let tag = a_full_sample();
    let copy = copy_with_a_new_id(&tag).unwrap();
    repo.save(&tag).await.unwrap();

    let saved = repo.save(&copy).await;

    if own_part_ids(&tag).is_empty() {
        assert!(saved.is_ok(), "{saved:?}");
    } else {
        assert!(
            matches!(&saved, Err(RepoError::Conflict(columns)) if columns == &["id"]),
            "{saved:?}"
        );
    }
}
