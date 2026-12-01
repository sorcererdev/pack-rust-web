//! Exercises kept in memory, for the tests of use cases: the promises of `ExerciseRepo`
//! (every exercise is everyone's), with no database. It sees no other
//! aggregate, so a delete is never refused as `RepoError::InUse` here, as it is in SQLite while
//! another aggregate's rows point at the exercise.
#![cfg(test)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;

use crate::features::exercises::adapters::exercise_rows::{ExerciseRows, full_sample, to_rows};
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

/// The exercises a test saved, whole, in the order they were saved.
#[derive(Default)]
pub struct MemoryExerciseRepo {
    kept: Mutex<Vec<Exercise>>,
}

impl MemoryExerciseRepo {
    /// The kept exercises, locked. A test that panicked while holding the lock left them
    /// half-changed, which is a storage failure here.
    fn kept(&self) -> Result<MutexGuard<'_, Vec<Exercise>>, RepoError> {
        self.kept
            .lock()
            .map_err(|_| RepoError::Storage("a test panicked while holding the lock".to_string()))
    }

    /// Keeps a new `full_sample` and gives it back: the exercise a
    /// use case's test starts from. Its references are fresh ids with nothing kept behind them, so
    /// a test that needs one to be the person's keeps that one itself.
    ///
    /// Example: `let stored = repo.keep_a_sample();` then `repo.find(&stored.id())` finds it.
    pub fn keep_a_sample(&self) -> Exercise {
        let sample = full_sample();
        // A lock a panicking test left behind still holds every kept value, so a helper goes on.
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sample.clone());
        sample
    }
}

#[async_trait]
impl ExerciseRepo for MemoryExerciseRepo {
    async fn find(&self, id: &ExerciseId) -> Result<Option<Exercise>, RepoError> {
        let kept = self.kept()?;
        Ok(kept.iter().find(|stored| stored.id() == *id).cloned())
    }

    async fn list(&self) -> Result<Vec<Exercise>, RepoError> {
        let mut found = self.kept()?.clone();
        found.sort_by_key(|stored| std::cmp::Reverse(stored.id()));
        Ok(found)
    }

    async fn save(&self, exercise: &Exercise) -> Result<(), RepoError> {
        let mut kept = self.kept()?;
        if parts_kept_elsewhere(&kept, exercise) {
            return Err(RepoError::Conflict(vec!["id".to_string()]));
        }
        kept.retain(|stored| stored.id() != exercise.id());
        kept.push(exercise.clone());
        Ok(())
    }

    async fn delete(&self, id: &ExerciseId) -> Result<bool, RepoError> {
        let mut kept = self.kept()?;
        let before = kept.len();
        kept.retain(|stored| stored.id() != *id);
        Ok(kept.len() < before)
    }
}

/// Whether a part with an id of its own is in another kept exercise: SQLite keeps each such
/// id once in its table, across every exercise, so a save that moves a part must save the
/// one it leaves first. Parts with no id of their own get fresh keys and never clash.
fn parts_kept_elsewhere(kept: &[Exercise], exercise: &Exercise) -> bool {
    let ids = own_part_ids(exercise);
    kept.iter()
        .filter(|stored| stored.id() != exercise.id())
        .any(|stored| own_part_ids(stored).iter().any(|id| ids.contains(id)))
}

/// The ids of the parts of one exercise that have ids of their own, each with its table:
/// `items 0192…`.
pub fn own_part_ids(exercise: &Exercise) -> Vec<String> {
    let ExerciseRows { exercises: _ } = to_rows(exercise);
    std::iter::empty::<String>().collect()
}

#[path = "memory_exercise_repo_test.rs"]
mod tests;
