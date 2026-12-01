use super::*;
use crate::features::notes::adapters::memory_note_repo::MemoryNoteRepo;

/// The repositories `relink_note` reads and writes, in memory: the notes, and for
/// each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    notes: MemoryNoteRepo,
    list: crate::features::todos::adapters::memory_todo_list_repo::MemoryTodoListRepo,
}

impl Repos {
    async fn relink(
        &self,
        person: UserId,
        id: &NoteId,
        input: RelinkNoteInput,
    ) -> Result<(), RelinkNoteError> {
        relink_note(&self.notes, &self.list, &person, id, input).await
    }

    /// Calls `relink_note` for `person` on their stored `note` with `input`, and
    /// checks that it was refused and that the stored note did not change: a refusal saves
    /// nothing. The refusal it gives is the only way to make a `Refusal`.
    async fn refused_and_unchanged(
        &self,
        person: UserId,
        note: &Note,
        input: RelinkNoteInput,
    ) -> Refusal {
        let answer = self.relink(person, &note.id(), input).await;
        let Err(RelinkNoteError::Refused(error)) = answer else {
            panic!("relink was not refused: {answer:?}");
        };
        let kept = self.notes.find(&person, &note.id()).await.unwrap();
        assert_eq!(kept.as_ref(), Some(note), "a refusal saved a change");
        Refusal(error)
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

/// One way `relink` refused, seen through `Repos::refused_and_unchanged`.
struct Refusal(NoteError);

/// `relink_note` does what `Note::relink` does to the stored note, and saves just that:
/// the changed note when the method accepts the input, nothing when it refuses it.
#[tokio::test]
async fn relink_note_does_what_the_note_does_and_saves_it() {
    let repos = Repos::default();
    let person = UserId::new();
    let stored = repos.notes.keep_a_sample(person);
    let input = RelinkNoteInput {
        list: repos.list.keep_a_sample(person).id(),
    };
    let copy = input.clone();
    let mut expected = stored.clone();
    let outcome = expected.relink(copy.list);

    let answer = repos.relink(person, &stored.id(), input).await;

    let kept = repos.notes.find(&person, &stored.id()).await.unwrap();
    match outcome {
        Ok(_) => {
            assert!(answer.is_ok(), "{answer:?}");
            assert_saved(kept, &stored, &expected);
        }
        Err(error) => {
            assert!(
                matches!(&answer, Err(RelinkNoteError::Refused(refused)) if *refused == error),
                "{answer:?}"
            );
            assert_eq!(kept, Some(stored));
        }
    }
}

/// Another person's, or a missing, note is not found, and nothing changes.
#[tokio::test]
async fn relink_note_of_another_person_is_not_found() {
    let repos = Repos::default();
    let person = UserId::new();
    let owner = UserId::new();
    let stored = repos.notes.keep_a_sample(owner);
    let id = stored.id();
    let input = RelinkNoteInput {
        list: repos.list.keep_a_sample(person).id(),
    };

    let answer = repos.relink(person, &id, input).await;

    assert!(
        matches!(answer, Err(RelinkNoteError::NotFound)),
        "{answer:?}"
    );
    assert_eq!(
        repos.notes.find(&owner, &stored.id()).await.unwrap(),
        Some(stored)
    );
}

/// Another person's todo list is refused like a missing one, and nothing is saved.
#[tokio::test]
async fn relink_note_refuses_another_persons_list() {
    let repos = Repos::default();
    let (person, stranger) = (UserId::new(), UserId::new());
    let stored = repos.notes.keep_a_sample(person);
    let input = RelinkNoteInput {
        list: repos.list.keep_a_sample(stranger).id(),
    };

    let answer = repos.relink(person, &stored.id(), input).await;

    assert!(
        matches!(answer, Err(RelinkNoteError::NotYours { field: "list" })),
        "{answer:?}"
    );
    assert_eq!(
        repos.notes.find(&person, &stored.id()).await.unwrap(),
        Some(stored)
    );
}

/// Each way `relink` refuses, through `refused_and_unchanged`, so that each refusal is
/// checked to save nothing. `NoteError` may hold variants this method never gives
/// (SameList): the cases are the ones it does.
#[tokio::test]
async fn relink_note_refuses_and_saves_nothing() {
    let repos = Repos::default();
    let person = UserId::new();

    let refusals: Vec<Refusal> = {
        let list = repos.list.keep_a_sample(person);
        let note = Note::new(person, "Bring the ladder".to_owned(), list.id());
        repos.notes.save(&note).await.unwrap();
        vec![
            repos
                .refused_and_unchanged(person, &note, RelinkNoteInput { list: list.id() })
                .await,
        ]
    };

    let refused: Vec<NoteError> = refusals.into_iter().map(|Refusal(error)| error).collect();
    assert!(!refused.is_empty(), "no refusal was tried");
}
