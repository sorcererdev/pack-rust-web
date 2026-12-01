use super::*;
use crate::features::notes::adapters::memory_note_repo::MemoryNoteRepo;

#[tokio::test]
async fn delete_note_removes_it() {
    let repo = MemoryNoteRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample(person);

    delete_note(&repo, &person, &stored.id()).await.unwrap();

    assert_eq!(repo.find(&person, &stored.id()).await.unwrap(), None);
}

#[tokio::test]
async fn delete_note_of_a_missing_id_is_not_found() {
    let repo = MemoryNoteRepo::default();

    let deleted = delete_note(&repo, &UserId::new(), &NoteId::new()).await;

    assert!(
        matches!(deleted, Err(DeleteNoteError::NotFound)),
        "{deleted:?}"
    );
}

/// Another person's note is out of reach: not found, and still there.
#[tokio::test]
async fn delete_note_of_another_person_is_not_found() {
    let repo = MemoryNoteRepo::default();
    let owner = UserId::new();
    let stored = repo.keep_a_sample(owner);

    let deleted = delete_note(&repo, &UserId::new(), &stored.id()).await;

    assert!(
        matches!(deleted, Err(DeleteNoteError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.find(&owner, &stored.id()).await.unwrap(), Some(stored));
}
