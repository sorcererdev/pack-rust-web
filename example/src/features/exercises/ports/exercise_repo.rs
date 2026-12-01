//! Where exercises are kept: the port a use case reads and writes them through.

use async_trait::async_trait;

use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::shared::repo::RepoError;

/// Every exercises, whole: the root with all its parts. Exercise is shared, so every person
/// reads the same ones. `SqliteExerciseRepo` keeps them in SQLite and `MemoryExerciseRepo` in
/// memory, for the tests of use cases; a use case takes it as `&dyn ExerciseRepo`.
#[async_trait]
pub trait ExerciseRepo: Send + Sync {
    /// The exercise with this id; `None` when there is none.
    async fn find(&self, id: &ExerciseId) -> Result<Option<Exercise>, RepoError>;

    /// Every exercises, newest first (by id, which grows with time).
    async fn list(&self) -> Result<Vec<Exercise>, RepoError>;

    /// Keeps the exercise as it is now: a new one is added, a stored one is replaced
    /// whole, its parts included. Nothing is kept when any part fails: `RepoError::Conflict`
    /// naming `id` when a part with its own id is still in another exercise (save the one
    /// it leaves first).
    async fn save(&self, exercise: &Exercise) -> Result<(), RepoError>;

    /// Removes the exercise with this id and all its parts; `false` when there was none,
    /// and `RepoError::InUse` while another aggregate's rows point at it.
    async fn delete(&self, id: &ExerciseId) -> Result<bool, RepoError>;
}
