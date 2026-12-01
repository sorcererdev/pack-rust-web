use super::*;
use crate::features::tags::adapters::memory_tag_repo::MemoryTagRepo;

#[tokio::test]
async fn find_tag_gives_the_stored_one() {
    let repo = MemoryTagRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample();

    let found = find_tag(&repo, &person, &stored.id()).await.unwrap();

    assert_eq!(found, stored);
}

#[tokio::test]
async fn find_tag_of_a_missing_id_is_not_found() {
    let repo = MemoryTagRepo::default();

    let found = find_tag(&repo, &UserId::new(), &TagId::new()).await;

    assert!(matches!(found, Err(FindTagError::NotFound)), "{found:?}");
}
