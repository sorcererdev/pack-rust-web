use super::*;
use crate::features::checklists::adapters::memory_checklist_repo::MemoryChecklistRepo;

#[tokio::test]
async fn list_checklists_gives_every_one() {
    let repo = MemoryChecklistRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample();

    let listed = list_checklists(&repo, &person).await.unwrap();

    assert_eq!(listed, vec![stored]);
}

#[tokio::test]
async fn a_checklist_has_a_label() {
    let repo = MemoryChecklistRepo::default();
    let stored = repo.keep_a_sample();

    assert!(!label(&stored).trim().is_empty());
}
