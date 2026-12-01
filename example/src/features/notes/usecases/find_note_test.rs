use super::*;
use crate::features::notes::adapters::memory_note_repo::MemoryNoteRepo;

#[tokio::test]
async fn find_note_gives_the_stored_one() {
    let repo = MemoryNoteRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample(person);

    let found = find_note(&repo, &person, &stored.id()).await.unwrap();

    assert_eq!(found, stored);
}

#[tokio::test]
async fn find_note_of_a_missing_id_is_not_found() {
    let repo = MemoryNoteRepo::default();

    let found = find_note(&repo, &UserId::new(), &NoteId::new()).await;

    assert!(matches!(found, Err(FindNoteError::NotFound)), "{found:?}");
}

#[tokio::test]
async fn find_note_of_another_person_is_not_found() {
    let repo = MemoryNoteRepo::default();
    let stored = repo.keep_a_sample(UserId::new());

    let found = find_note(&repo, &UserId::new(), &stored.id()).await;

    assert!(matches!(found, Err(FindNoteError::NotFound)), "{found:?}");
}
