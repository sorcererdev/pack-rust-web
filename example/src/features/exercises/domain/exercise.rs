//! Exercise: the root of one aggregate, written to be finished by hand.
//!
//! Its owned parts (a `Vec<Item>` field and the `Item` type) and its references to other roots
//! (a `tag: TagId` field) are written here by hand. Run `spellbook model Exercise` to see what
//! spellbook reads from this file.

crate::id_newtype!(ExerciseId);

/// The fields whose value no two `Exercise`s may share (no two of one person's, when it has
/// an owner), each given to the starter as `name:text:unique`. Nothing keeps this by itself:
/// once `spellbook new persistence` has made the root's table, add a unique index for each field
/// here with `spellbook new migration` (on the owner column and the field, or the field alone
/// when there is no owner).
pub const UNIQUE: &[&str] = &["name"];

/// One exercise. Its fields are private: the getters read them, and the methods that
/// change it go in the empty `impl` below.
#[derive(Debug, Clone, PartialEq)]
pub struct Exercise {
    id: ExerciseId,
    name: String,
}

impl Exercise {
    /// The exercise's id.
    pub fn id(&self) -> ExerciseId {
        self.id
    }

    /// The exercise's name.
    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    /// The one place it is put together from its parts: a new one, and one read back from
    /// storage.
    pub(crate) fn from_parts(id: ExerciseId, name: String) -> Exercise {
        Exercise { id, name }
    }

    /// A new exercise with an id of its own.
    pub fn new(name: String) -> Exercise {
        Exercise::from_parts(ExerciseId::new(), name)
    }

    /// Changes the values a person may edit: every field but the owner. This is the method the
    /// edit page and `update_exercise` call, and it is yours from now on: add the rule
    /// checks here (make it return a `Result` and refuse what the exercise may not hold),
    /// since nothing else stands between a person's input and the stored exercise.
    pub fn edit(&mut self, name: String) {
        self.name = name;
    }
}

// The other methods that change the exercise go here, one per thing a person can do to it.
impl Exercise {}

/// The sample exercise, one every rule accepts: the one the tests start from. Each
/// field takes its kind's sample, and an optional field is left empty.
#[cfg(test)]
pub fn sample() -> Exercise {
    Exercise::new(crate::shared::test::sample_text())
}

#[cfg(test)]
#[path = "exercise_test.rs"]
mod tests;
