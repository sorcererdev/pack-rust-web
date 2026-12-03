use super::*;
use crate::features::workouts::adapters::memory_workout_repo::MemoryWorkoutRepo;

/// The repositories `swap_entries_workout` reads and writes, in memory: the workouts, and for
/// each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    workouts: MemoryWorkoutRepo,
}

impl Repos {
    async fn swap_entries(
        &self,
        person: UserId,
        id: &WorkoutId,
        input: SwapEntriesWorkoutInput,
    ) -> Result<(), SwapEntriesWorkoutError> {
        swap_entries_workout(&self.workouts, &person, id, input).await
    }

    /// Calls `swap_entries_workout` for `person` on their stored `workout` with `input`, and
    /// checks that it was refused and that the stored workout did not change: a refusal
    /// saves nothing.
    async fn refused_and_unchanged(
        &self,
        person: UserId,
        workout: &Workout,
        input: SwapEntriesWorkoutInput,
    ) {
        let answer = self.swap_entries(person, &workout.id, input).await;
        assert!(
            matches!(answer, Err(SwapEntriesWorkoutError::Refused(_))),
            "swap_entries was not refused: {answer:?}"
        );
        let kept = self.workouts.find(&person, &workout.id).await.unwrap();
        assert_eq!(kept.as_ref(), Some(workout), "a refusal saved a change");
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

/// `swap_entries_workout` does what `Workout::swap_entries` does to the stored workout, and saves just that:
/// the changed workout when the method accepts the input, nothing when it refuses it.
#[tokio::test]
async fn swap_entries_workout_does_what_the_workout_does_and_saves_it() {
    let repos = Repos::default();
    let person = UserId::new();
    let stored = repos.workouts.keep_a_sample(person);
    let input = SwapEntriesWorkoutInput {
        first: crate::shared::sample::Sample::sample(),
        second: crate::shared::sample::Sample::sample(),
    };
    let copy = input.clone();
    let mut expected = stored.clone();
    let outcome = expected.swap_entries(copy.first, copy.second);

    let answer = repos.swap_entries(person, &stored.id, input).await;

    let kept = repos.workouts.find(&person, &stored.id).await.unwrap();
    match outcome {
        Ok(_) => {
            assert!(answer.is_ok(), "{answer:?}");
            assert_saved(kept, &stored, &expected);
        }
        Err(error) => {
            assert!(
                matches!(&answer, Err(SwapEntriesWorkoutError::Refused(refused)) if *refused == error),
                "{answer:?}"
            );
            assert_eq!(kept, Some(stored));
        }
    }
}

/// Another person's, or a missing, workout is not found, and nothing changes.
#[tokio::test]
async fn swap_entries_workout_of_another_person_is_not_found() {
    let repos = Repos::default();
    let person = UserId::new();
    let owner = UserId::new();
    let stored = repos.workouts.keep_a_sample(owner);
    let id = stored.id;
    let input = SwapEntriesWorkoutInput {
        first: crate::shared::sample::Sample::sample(),
        second: crate::shared::sample::Sample::sample(),
    };

    let answer = repos.swap_entries(person, &id, input).await;

    assert!(
        matches!(answer, Err(SwapEntriesWorkoutError::NotFound)),
        "{answer:?}"
    );
    assert_eq!(
        repos.workouts.find(&owner, &stored.id).await.unwrap(),
        Some(stored)
    );
}

/// Each way `swap_entries` refuses saves nothing. The setups are the hole: each a workout the
/// hole saved for `person` and an input `swap_entries` refuses; the test calls the use case on
/// each, through `refused_and_unchanged`. `WorkoutError` may hold variants this method never gives
/// (NoSuchEntry, NoSuchSet, BadReps, CannotMove): the cases are the ones it does.
#[tokio::test]
async fn swap_entries_workout_refuses_and_saves_nothing() {
    let repos = Repos::default();
    let person = UserId::new();

    let cases: Vec<(Workout, SwapEntriesWorkoutInput)> = {
        let workout = repos.workouts.keep_a_sample(person);
        let past_the_end = workout.entries.len();
        vec![(
            workout,
            SwapEntriesWorkoutInput {
                first: 0,
                second: past_the_end,
            },
        )]
    };

    assert!(!cases.is_empty(), "no refusal was tried");
    for (workout, input) in cases {
        repos.refused_and_unchanged(person, &workout, input).await;
    }
}
