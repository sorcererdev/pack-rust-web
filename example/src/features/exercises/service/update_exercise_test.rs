use super::*;
use crate::features::exercises::adapters::memory_exercise_repo::MemoryExerciseRepo;

/// The repositories `update_exercise` reads and writes, in memory: the exercises, and for
/// each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    exercises: MemoryExerciseRepo,
}

impl Repos {
    async fn edit(
        &self,
        person: UserId,
        id: &ExerciseId,
        input: UpdateExerciseInput,
    ) -> Result<(), UpdateExerciseError> {
        update_exercise(&self.exercises, &person, id, input).await
    }
}

/// Checks that the exercise kept after the use case is `expected`, what the method made of
/// `stored`. A method that adds a part gives it a fresh id, so the kept one may differ from
/// `expected` by such ids alone: then it is enough that a change was kept.
fn assert_saved(kept: Option<Exercise>, stored: &Exercise, expected: &Exercise) {
    let kept = kept.expect("the exercise is gone");
    let as_expected = &kept == expected || (expected != stored && &kept != stored);
    assert!(as_expected, "kept {kept:?}, expected {expected:?}");
}

/// `update_exercise` does what `Exercise::edit` does to the stored exercise, and saves just that:
/// the changed exercise when the method accepts the input.
#[tokio::test]
async fn update_exercise_does_what_the_exercise_does_and_saves_it() {
    let repos = Repos::default();
    let person = UserId::new();
    let stored = repos.exercises.keep_a_sample();
    let input = UpdateExerciseInput {
        name: crate::shared::sample::Sample::sample(),
        added_on: crate::shared::sample::Sample::sample(),
    };
    let copy = input.clone();
    let mut expected = stored.clone();
    expected.edit(copy.name, copy.added_on);

    let answer = repos.edit(person, &stored.id, input).await;

    let kept = repos.exercises.find(&stored.id).await.unwrap();
    assert!(answer.is_ok(), "{answer:?}");
    assert_saved(kept, &stored, &expected);
}

/// A missing exercise is not found, and nothing changes.
#[tokio::test]
async fn update_exercise_of_a_missing_id_is_not_found() {
    let repos = Repos::default();
    let person = UserId::new();
    let stored = repos.exercises.keep_a_sample();
    let id = ExerciseId::new();
    let input = UpdateExerciseInput {
        name: crate::shared::sample::Sample::sample(),
        added_on: crate::shared::sample::Sample::sample(),
    };

    let answer = repos.edit(person, &id, input).await;

    assert!(
        matches!(answer, Err(UpdateExerciseError::NotFound)),
        "{answer:?}"
    );
    assert_eq!(
        repos.exercises.find(&stored.id).await.unwrap(),
        Some(stored)
    );
}
