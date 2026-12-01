use super::*;
use crate::features::notes::adapters::memory_note_repo::MemoryNoteRepo;

#[tokio::test]
async fn list_notes_gives_the_persons_own_only() {
    let repo = MemoryNoteRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample(person);
    repo.keep_a_sample(UserId::new());

    let listed = list_notes(&repo, &person).await.unwrap();

    assert_eq!(listed, vec![stored]);
}
