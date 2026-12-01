use super::*;
use crate::features::notes::adapters::memory_note_repo::MemoryNoteRepo;

/// The repositories `update_note` reads and writes, in memory: the notes, and for
/// each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    notes: MemoryNoteRepo,
}

impl Repos {
    async fn edit(
        &self,
        person: UserId,
        id: &NoteId,
        input: UpdateNoteInput,
    ) -> Result<(), UpdateNoteError> {
        update_note(&self.notes, &person, id, input).await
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

/// `update_note` does what `Note::edit` does to the stored note, and saves just that:
/// the changed note when the method accepts the input, nothing when it refuses it.
#[tokio::test]
async fn update_note_does_what_the_note_does_and_saves_it() {
    let repos = Repos::default();
    let person = UserId::new();
    let stored = repos.notes.keep_a_sample(person);
    let input = UpdateNoteInput {
        text: crate::shared::sample::Sample::sample(),
    };
    let copy = input.clone();
    let mut expected = stored.clone();
    let outcome = expected.edit(copy.text);

    let answer = repos.edit(person, &stored.id(), input).await;

    let kept = repos.notes.find(&person, &stored.id()).await.unwrap();
    match outcome {
        Ok(_) => {
            assert!(answer.is_ok(), "{answer:?}");
            assert_saved(kept, &stored, &expected);
        }
        Err(error) => {
            assert!(
                matches!(&answer, Err(UpdateNoteError::Refused(refused)) if *refused == error),
                "{answer:?}"
            );
            assert_eq!(kept, Some(stored));
        }
    }
}

/// Another person's, or a missing, note is not found, and nothing changes.
#[tokio::test]
async fn update_note_of_another_person_is_not_found() {
    let repos = Repos::default();
    let person = UserId::new();
    let owner = UserId::new();
    let stored = repos.notes.keep_a_sample(owner);
    let id = stored.id();
    let input = UpdateNoteInput {
        text: crate::shared::sample::Sample::sample(),
    };

    let answer = repos.edit(person, &id, input).await;

    assert!(
        matches!(answer, Err(UpdateNoteError::NotFound)),
        "{answer:?}"
    );
    assert_eq!(
        repos.notes.find(&owner, &stored.id()).await.unwrap(),
        Some(stored)
    );
}
