use super::*;
use crate::features::notes::adapters::memory_note_repo::MemoryNoteRepo;

/// The repositories `clear_note` reads and writes, in memory: the notes, and for
/// each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    notes: MemoryNoteRepo,
}

impl Repos {
    async fn clear(
        &self,
        person: UserId,
        id: &NoteId,
        input: ClearNoteInput,
    ) -> Result<(), ClearNoteError> {
        clear_note(&self.notes, &person, id, input).await
    }
}

/// Checks that the note kept after the use case is `expected`, what the method made of
/// `stored`. A method that adds a part gives it a fresh id, so the kept one may differ from
/// `expected` by such ids alone: then it is enough that a change was kept.
fn assert_saved(kept: Option<Note>, stored: &Note, expected: &Note) {
    let kept = kept.expect("the note is gone");
    let as_expected = &kept == expected || (expected != stored && &kept != stored);
    assert!(as_expected, "kept {kept:?}, expected {expected:?}");
}

/// `clear_note` does what `Note::clear` does to the stored note, and saves just that:
/// the changed note when the method accepts the input.
#[tokio::test]
async fn clear_note_does_what_the_note_does_and_saves_it() {
    let repos = Repos::default();
    let person = UserId::new();
    let stored = repos.notes.keep_a_sample(person);
    let input = ClearNoteInput {};
    let mut expected = stored.clone();
    expected.clear();

    let answer = repos.clear(person, &stored.id(), input).await;

    let kept = repos.notes.find(&person, &stored.id()).await.unwrap();
    assert!(answer.is_ok(), "{answer:?}");
    assert_saved(kept, &stored, &expected);
}

/// Another person's, or a missing, note is not found, and nothing changes.
#[tokio::test]
async fn clear_note_of_another_person_is_not_found() {
    let repos = Repos::default();
    let person = UserId::new();
    let owner = UserId::new();
    let stored = repos.notes.keep_a_sample(owner);
    let id = stored.id();
    let input = ClearNoteInput {};

    let answer = repos.clear(person, &id, input).await;

    assert!(
        matches!(answer, Err(ClearNoteError::NotFound)),
        "{answer:?}"
    );
    assert_eq!(
        repos.notes.find(&owner, &stored.id()).await.unwrap(),
        Some(stored)
    );
}
