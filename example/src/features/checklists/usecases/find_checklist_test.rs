use super::*;
use crate::features::checklists::adapters::memory_checklist_repo::MemoryChecklistRepo;

#[tokio::test]
async fn find_checklist_gives_the_stored_one() {
    let repo = MemoryChecklistRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample();

    let found = find_checklist(&repo, &person, &stored.id).await.unwrap();

    assert_eq!(found, stored);
}

#[tokio::test]
async fn find_checklist_of_a_missing_id_is_not_found() {
    let repo = MemoryChecklistRepo::default();

    let found = find_checklist(&repo, &UserId::new(), &ChecklistId::new()).await;

    assert!(
        matches!(found, Err(FindChecklistError::NotFound)),
        "{found:?}"
    );
}
