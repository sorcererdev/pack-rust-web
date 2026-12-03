//! Workouts kept in memory, for the tests of use cases: the promises of `WorkoutRepo`
//! (each person reaches only their own), with no database. It sees no other
//! aggregate, so a delete is never refused as `RepoError::InUse` here, as it is in SQLite while
//! another aggregate's rows point at the workout.
#![cfg(test)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::adapters::workout_rows::{WorkoutRows, full_sample, to_rows};
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

/// The workouts a test saved, whole, in the order they were saved.
#[derive(Default)]
pub struct MemoryWorkoutRepo {
    kept: Mutex<Vec<Workout>>,
}

impl MemoryWorkoutRepo {
    /// The kept workouts, locked. A test that panicked while holding the lock left them
    /// half-changed, which is a storage failure here.
    fn kept(&self) -> Result<MutexGuard<'_, Vec<Workout>>, RepoError> {
        self.kept
            .lock()
            .map_err(|_| RepoError::Storage("a test panicked while holding the lock".to_string()))
    }

    /// Keeps a new `full_sample` of `owner`'s and gives it back: the workout a
    /// use case's test starts from. Its references are fresh ids with nothing kept behind them, so
    /// a test that needs one to be the person's keeps that one itself.
    ///
    /// Example: `let stored = repo.keep_a_sample(owner);` then `repo.find(&owner, &stored.id)` finds it.
    pub fn keep_a_sample(&self, owner: UserId) -> Workout {
        let sample = full_sample(
            owner,
            crate::features::exercises::domain::exercise::ExerciseId::new(),
        );
        // A lock a panicking test left behind still holds every kept value, so a helper goes on.
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sample.clone());
        sample
    }
}

#[async_trait]
impl WorkoutRepo for MemoryWorkoutRepo {
    async fn find(&self, owner: &UserId, id: &WorkoutId) -> Result<Option<Workout>, RepoError> {
        let kept = self.kept()?;
        Ok(kept
            .iter()
            .find(|stored| stored.id == *id && stored.owner == *owner)
            .cloned())
    }

    async fn list(&self, owner: &UserId) -> Result<Vec<Workout>, RepoError> {
        let mut found: Vec<Workout> = self
            .kept()?
            .iter()
            .filter(|stored| stored.owner == *owner)
            .cloned()
            .collect();
        found.sort_by_key(|stored| std::cmp::Reverse(stored.id));
        Ok(found)
    }

    async fn save(&self, workout: &Workout) -> Result<(), RepoError> {
        let mut kept = self.kept()?;
        let taken_by_another = kept
            .iter()
            .any(|stored| stored.id == workout.id && stored.owner != workout.owner);
        if taken_by_another {
            return Err(RepoError::Conflict(vec![
                "id".to_string(),
                "owner_id".to_string(),
            ]));
        }
        if parts_kept_elsewhere(&kept, workout) {
            return Err(RepoError::Conflict(vec!["id".to_string()]));
        }
        kept.retain(|stored| stored.id != workout.id);
        kept.push(workout.clone());
        Ok(())
    }

    async fn delete(&self, owner: &UserId, id: &WorkoutId) -> Result<bool, RepoError> {
        let mut kept = self.kept()?;
        let before = kept.len();
        kept.retain(|stored| !(stored.id == *id && stored.owner == *owner));
        Ok(kept.len() < before)
    }
}

/// Whether a part with an id of its own is in another kept workout: SQLite keeps each such
/// id once in its table, across every workout, so a save that moves a part must save the
/// one it leaves first. Parts with no id of their own get fresh keys and never clash.
fn parts_kept_elsewhere(kept: &[Workout], workout: &Workout) -> bool {
    let ids = own_part_ids(workout);
    kept.iter()
        .filter(|stored| stored.id != workout.id)
        .any(|stored| own_part_ids(stored).iter().any(|id| ids.contains(id)))
}

/// The ids of the parts of one workout that have ids of their own, each with its table:
/// `items 0192…`.
pub fn own_part_ids(workout: &Workout) -> Vec<String> {
    let WorkoutRows {
        workouts: _,
        entries,
        sets,
    } = to_rows(workout);
    std::iter::empty::<String>()
        .chain(entries.iter().map(|row| format!("entries {}", row.id)))
        .chain(sets.iter().map(|row| format!("sets {}", row.id)))
        .collect()
}

#[path = "memory_workout_repo_test.rs"]
mod tests;
