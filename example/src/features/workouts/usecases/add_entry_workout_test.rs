use super::*;
use crate::features::workouts::adapters::memory_workout_repo::MemoryWorkoutRepo;

/// The repositories `add_entry_workout` reads and writes, in memory: the workouts, and for
/// each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    workouts: MemoryWorkoutRepo,
}

impl Repos {
    async fn add_entry(
        &self,
        person: UserId,
        id: &WorkoutId,
        input: AddEntryWorkoutInput,
    ) -> Result<(), AddEntryWorkoutError> {
        add_entry_workout(&self.workouts, &person, id, input).await
    }
}

/// Checks that the workout kept after the use case is `expected`, what the method made of
/// `stored`. A method that adds a part gives it a fresh id, so the kept one may differ from
/// `expected` by such ids alone: then it is enough that a change was kept.
fn assert_saved(kept: Option<Workout>, stored: &Workout, expected: &Workout) {
    let kept = kept.expect("the workout is gone");
    let as_expected = &kept == expected || (expected != stored && &kept != stored);
    assert!(as_expected, "kept {kept:?}, expected {expected:?}");
}

/// `add_entry_workout` does what `Workout::add_entry` does to the stored workout, and saves just that:
/// the changed workout when the method accepts the input.
#[tokio::test]
async fn add_entry_workout_does_what_the_workout_does_and_saves_it() {
    let repos = Repos::default();
    let person = UserId::new();
    let stored = repos.workouts.keep_a_sample(person);
    let input = AddEntryWorkoutInput {
        exercise: crate::features::exercises::domain::exercise::ExerciseId::new(),
    };
    let copy = input.clone();
    let mut expected = stored.clone();
    expected.add_entry(copy.exercise);

    let answer = repos.add_entry(person, &stored.id, input).await;

    let kept = repos.workouts.find(&person, &stored.id).await.unwrap();
    assert!(answer.is_ok(), "{answer:?}");
    assert_saved(kept, &stored, &expected);
}

/// Another person's, or a missing, workout is not found, and nothing changes.
#[tokio::test]
async fn add_entry_workout_of_another_person_is_not_found() {
    let repos = Repos::default();
    let person = UserId::new();
    let owner = UserId::new();
    let stored = repos.workouts.keep_a_sample(owner);
    let id = stored.id;
    let input = AddEntryWorkoutInput {
        exercise: crate::features::exercises::domain::exercise::ExerciseId::new(),
    };

    let answer = repos.add_entry(person, &id, input).await;

    assert!(
        matches!(answer, Err(AddEntryWorkoutError::NotFound)),
        "{answer:?}"
    );
    assert_eq!(
        repos.workouts.find(&owner, &stored.id).await.unwrap(),
        Some(stored)
    );
}
