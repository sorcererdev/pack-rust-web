//! Task: one of a person's tasks.

use time::Date;
use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::project::ProjectId;
use crate::shared::form::FieldErrors;

crate::id_newtype!(TaskId);

/// The fields no two of a person's tasks may share, as the form names them: the
/// database keeps each with a unique index on `(user_id, field)`, and a second row with the same
/// value gets "Already taken" on that field. Empty when no field is unique.
///
/// Example: with `name:text:unique` it is `&["name"]`, and two of one person's rows cannot have
/// the same name, while two people may each have one.
pub const UNIQUE: &[&str] = &[
    // unique fields
];

/// One of a person's tasks.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: TaskId,
    pub user_id: UserId,
    pub project_id: ProjectId,
    pub title: String,
    pub due_on: Date,
    pub hours: f64,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub notes: Option<String>,
    pub done: bool,
}

/// What a person gives to make a new task or to change one: every field but the id, the
/// owner and the times.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskInput {
    pub project_id: ProjectId,
    pub title: String,
    pub due_on: Date,
    pub hours: f64,
    pub notes: Option<String>,
    pub done: bool,
}

impl Task {
    /// A new task of `user`'s, made at `now`, when `input` keeps the rules: every
    /// required text filled in, and what `invariants` adds. Otherwise every message, field by
    /// field.
    ///
    /// Example: with a required text left as spaces, the error has `Fill this in` for it.
    pub fn new(user: UserId, input: TaskInput, now: OffsetDateTime) -> Result<Task, FieldErrors> {
        let input = checked(input)?;
        Ok(Task::from_parts(TaskId::new(), user, input, now, now))
    }

    /// This task with `input`'s values, changed at `now`, under the same rules as
    /// `new`. The id, the owner and the time it was made stay.
    pub fn update(self, input: TaskInput, now: OffsetDateTime) -> Result<Task, FieldErrors> {
        let input = checked(input)?;
        Ok(Task::from_parts(
            self.id,
            self.user_id,
            input,
            self.created_at,
            now,
        ))
    }

    /// The input that makes this task again: what its edit form starts from.
    pub fn as_input(&self) -> TaskInput {
        TaskInput {
            project_id: self.project_id,
            title: self.title.clone(),
            due_on: self.due_on,
            hours: self.hours,
            notes: self.notes.clone(),
            done: self.done,
            // input fields
        }
    }

    /// How a list or a `<select>` names this task: its first field, as text (empty
    /// when that field is). Change it to what reads best.
    pub fn label(&self) -> String {
        self.project_id.to_string()
    }

    /// The one place a new task is put together from its parts.
    fn from_parts(
        id: TaskId,
        user_id: UserId,
        input: TaskInput,
        created_at: OffsetDateTime,
        updated_at: OffsetDateTime,
    ) -> Task {
        Task {
            id,
            user_id,
            project_id: input.project_id,
            title: input.title,
            due_on: input.due_on,
            hours: input.hours,
            notes: input.notes,
            done: input.done,
            // fields
            created_at,
            updated_at,
        }
    }
}

/// `input` when it keeps the rules: each required text filled in, and `invariants`. Otherwise
/// every message.
fn checked(input: TaskInput) -> Result<TaskInput, FieldErrors> {
    let errors = invariants(&input);
    let errors = errors.with_when(input.title.trim().is_empty(), "title", "Fill this in");

    // checks
    errors.or_ok(input)
}

/// The rules every task keeps beyond "filled in", as messages per field; none when it
/// keeps them. A rule that needs other rows is not one of these: a value unique to the person is
/// a field written `name:text:unique` (or `spellbook new add-unique` for a model already made),
/// kept by the database and listed in `UNIQUE`.
fn invariants(input: &TaskInput) -> FieldErrors {
    FieldErrors::default().with_when(input.hours <= 0.0, "hours", "More than 0")
}

/// An input every rule of the fields accepts: the one sample the tests of the domain, the
/// repository and the form all start from. When a rule refuses one of these values, change it
/// here and every test follows.
///
/// Example: with a rule that `hours` is at most 24, change its `82.5` to `7.5`.
#[cfg(test)]
pub fn sample_input() -> TaskInput {
    TaskInput {
        project_id: ProjectId::new(),
        title: crate::shared::test::sample_text(),
        due_on: time::macros::date!(2026 - 11 - 27),
        hours: 82.5,
        notes: Some(crate::shared::test::sample_text()),
        done: true,
        // sample input fields
    }
}

#[cfg(test)]
#[path = "task_test.rs"]
mod tests;
