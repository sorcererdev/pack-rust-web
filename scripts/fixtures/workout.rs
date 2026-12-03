//! Workout: one person's session on a day, each entry one exercise with the sets done of it.
//! Its methods show each place a form can go: on the workout (add_entry), inside one entry
//! (log_set), beside one set inside its entry (remove_set), beside each entry by its place
//! (move_up), and once with its places as fields when they lead to no one entry (swap_entries).

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::ExerciseId;
use time::Date;

crate::id_newtype!(WorkoutId);
crate::id_newtype!(EntryId);
crate::id_newtype!(SetId);

/// One workout. It owns its entries and each entry its sets.
#[derive(Debug, Clone, PartialEq)]
pub struct Workout {
    pub id: WorkoutId,
    pub owner: UserId,
    pub performed_on: Date,
    pub entries: Vec<Entry>,
}

/// One exercise done in a workout, with its sets in the order they were done.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub id: EntryId,
    pub exercise: ExerciseId,
    pub sets: Vec<Set>,
}

/// One set: a weight lifted a number of times.
#[derive(Debug, Clone, PartialEq)]
pub struct Set {
    pub id: SetId,
    pub reps: i64,
    pub weight: f64,
}

impl Workout {
    /// A new workout with no entries yet.
    pub fn new(owner: UserId, performed_on: time::Date) -> Workout {
        Workout {
            id: WorkoutId::new(),
            owner,
            performed_on,
            entries: Vec::new(),
        }
    }

    /// Changes the day it was done.
    pub fn edit(&mut self, performed_on: time::Date) {
        self.performed_on = performed_on;
    }

    /// Adds an entry for an exercise, with no sets yet, at the end.
    pub fn add_entry(&mut self, exercise: ExerciseId) {
        self.entries.push(Entry {
            id: EntryId::new(),
            exercise,
            sets: Vec::new(),
        });
    }

    /// Logs a set on one entry: refused when the entry is not this workout's or reps are under 1.
    pub fn log_set(&mut self, entry: EntryId, reps: i64, weight: f64) -> Result<(), WorkoutError> {
        if reps < 1 {
            return Err(WorkoutError::BadReps);
        }
        let entry = self.entry_mut(entry)?;
        entry.sets.push(Set {
            id: SetId::new(),
            reps,
            weight,
        });
        Ok(())
    }

    /// Removes one set of one entry.
    pub fn remove_set(&mut self, entry: EntryId, set: SetId) -> Result<(), WorkoutError> {
        let entry = self.entry_mut(entry)?;
        let before = entry.sets.len();
        entry.sets.retain(|found| found.id != set);
        match entry.sets.len() < before {
            true => Ok(()),
            false => Err(WorkoutError::NoSuchSet),
        }
    }

    /// Moves the entry at this place one up: refused for the first one, or a place past the end.
    pub fn move_up(&mut self, entry: usize) -> Result<(), WorkoutError> {
        if entry == 0 || entry >= self.entries.len() {
            return Err(WorkoutError::CannotMove);
        }
        self.entries.swap(entry - 1, entry);
        Ok(())
    }

    /// Swaps two entries by their places: refused when either is past the end. Two places lead to
    /// no one entry, so its form asks for both and sits once below the entries.
    pub fn swap_entries(&mut self, first: usize, second: usize) -> Result<(), WorkoutError> {
        if first >= self.entries.len() || second >= self.entries.len() {
            return Err(WorkoutError::CannotMove);
        }
        self.entries.swap(first, second);
        Ok(())
    }

    fn entry_mut(&mut self, entry: EntryId) -> Result<&mut Entry, WorkoutError> {
        self.entries
            .iter_mut()
            .find(|found| found.id == entry)
            .ok_or(WorkoutError::NoSuchEntry)
    }
}

#[derive(Debug, PartialEq)]
pub enum WorkoutError {
    NoSuchEntry,
    NoSuchSet,
    BadReps,
    CannotMove,
}

#[cfg(test)]
#[path = "workout_test.rs"]
mod tests;
