//! Exercise repo in SQLite.

use async_trait::async_trait;
use sqlx::SqlitePool;
use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::{Exercise, ExerciseId};
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

pub struct SqliteExerciseRepo {
    pool: SqlitePool,
}

impl SqliteExerciseRepo {
    pub fn new(pool: SqlitePool) -> SqliteExerciseRepo {
        SqliteExerciseRepo { pool }
    }
}

/// An `exercises` row as stored.
#[derive(sqlx::FromRow)]
struct ExerciseRow {
    id: ExerciseId,
    user_id: UserId,
    name: String,
    created_at: OffsetDateTime,
}

impl From<ExerciseRow> for Exercise {
    fn from(row: ExerciseRow) -> Exercise {
        Exercise {
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl ExerciseRepo for SqliteExerciseRepo {
    async fn list(&self, user: &UserId) -> Result<Vec<Exercise>, RepoError> {
        let rows = sqlx::query_as::<_, ExerciseRow>(
            "SELECT id, user_id, name, created_at FROM exercises WHERE user_id = ?1 ORDER BY name",
        )
        .bind(user)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(Exercise::from).collect())
    }

    async fn insert(&self, user: &UserId, exercise: &Exercise) -> Result<(), RepoError> {
        sqlx::query(
            "INSERT INTO exercises (id, user_id, name, created_at) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(exercise.id)
        .bind(user)
        .bind(&exercise.name)
        .bind(exercise.created_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "sqlite_exercise_repo_test.rs"]
mod tests;
