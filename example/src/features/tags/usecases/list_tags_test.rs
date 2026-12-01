use super::*;
use crate::features::tags::adapters::memory_tag_repo::MemoryTagRepo;

#[tokio::test]
async fn list_tags_gives_every_one() {
    let repo = MemoryTagRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample();

    let listed = list_tags(&repo, &person).await.unwrap();

    assert_eq!(listed, vec![stored]);
}

#[tokio::test]
async fn a_tag_has_a_label() {
    let repo = MemoryTagRepo::default();
    let stored = repo.keep_a_sample();

    assert!(!label(&stored).trim().is_empty());
}
