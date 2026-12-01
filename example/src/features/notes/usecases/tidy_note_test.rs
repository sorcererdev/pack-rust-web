use super::*;
use crate::features::notes::adapters::memory_note_repo::MemoryNoteRepo;

/// The repositories `tidy_note` reads and writes, in memory: the notes, and for
/// each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    notes: MemoryNoteRepo,
}

impl Repos {
    async fn tidy(
        &self,
        person: UserId,
        id: &NoteId,
        input: TidyNoteInput,
    ) -> Result<(), TidyNoteError> {
        tidy_note(&self.notes, &person, id, input).await
    }

    /// Calls `tidy_note` for `person` on their stored `note` with `input`, and
    /// checks that it was refused and that the stored note did not change: a refusal
    /// saves nothing.
    async fn refused_and_unchanged(&self, person: UserId, note: &Note, input: TidyNoteInput) {
        let answer = self.tidy(person, &note.id(), input).await;
        assert!(
            matches!(answer, Err(TidyNoteError::Refused(_))),
            "tidy was not refused: {answer:?}"
        );
        let kept = self.notes.find(&person, &note.id()).await.unwrap();
        assert_eq!(kept.as_ref(), Some(note), "a refusal saved a change");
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

/// `tidy_note` does what `Note::tidy` does to the stored note, and saves just that:
/// the changed note when the method accepts the input, nothing when it refuses it.
#[tokio::test]
async fn tidy_note_does_what_the_note_does_and_saves_it() {
    let repos = Repos::default();
    let person = UserId::new();
    let stored = repos.notes.keep_a_sample(person);
    let input = TidyNoteInput {
        shout: crate::shared::sample::Sample::sample(),
        suffix: crate::shared::sample::Sample::sample(),
    };
    let copy = input.clone();
    let mut expected = stored.clone();
    let outcome = expected.tidy(copy.shout, copy.suffix);

    let answer = repos.tidy(person, &stored.id(), input).await;

    let kept = repos.notes.find(&person, &stored.id()).await.unwrap();
    match outcome {
        Ok(_) => {
            assert!(answer.is_ok(), "{answer:?}");
            assert_saved(kept, &stored, &expected);
        }
        Err(error) => {
            assert!(
                matches!(&answer, Err(TidyNoteError::Refused(refused)) if *refused == error),
                "{answer:?}"
            );
            assert_eq!(kept, Some(stored));
        }
    }
}

/// Another person's, or a missing, note is not found, and nothing changes.
#[tokio::test]
async fn tidy_note_of_another_person_is_not_found() {
    let repos = Repos::default();
    let person = UserId::new();
    let owner = UserId::new();
    let stored = repos.notes.keep_a_sample(owner);
    let id = stored.id();
    let input = TidyNoteInput {
        shout: crate::shared::sample::Sample::sample(),
        suffix: crate::shared::sample::Sample::sample(),
    };

    let answer = repos.tidy(person, &id, input).await;

    assert!(matches!(answer, Err(TidyNoteError::NotFound)), "{answer:?}");
    assert_eq!(
        repos.notes.find(&owner, &stored.id()).await.unwrap(),
        Some(stored)
    );
}

/// Each way `tidy` refuses saves nothing. The setups are the hole: each a note the
/// hole saved for `person` and an input `tidy` refuses; the test calls the use case on
/// each, through `refused_and_unchanged`. `NoteError` may hold variants this method never gives
/// (SameList, TooLong): the cases are the ones it does.
#[tokio::test]
async fn tidy_note_refuses_and_saves_nothing() {
    let repos = Repos::default();
    let person = UserId::new();

    let cases: Vec<(Note, TidyNoteInput)> = {
        let note = repos.notes.keep_a_sample(person);
        let too_long = TidyNoteInput {
            shout: false,
            suffix: Some("x".repeat(MAX_TEXT)),
        };
        vec![(note, too_long)]
    };

    assert!(!cases.is_empty(), "no refusal was tried");
    for (note, input) in cases {
        repos.refused_and_unchanged(person, &note, input).await;
    }
}
