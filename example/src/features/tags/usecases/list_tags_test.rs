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
