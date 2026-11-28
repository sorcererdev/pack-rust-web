//! Exercises in SQLite: the `exercises` table, every statement scoped by
//! `user_id`.

use async_trait::async_trait;
use sqlx::{AssertSqlSafe, SqlitePool};
use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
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

/// The columns every SELECT reads. The fields' names are quoted, so a field may be named like
/// an SQL word (`group`, `order`). The SELECTs are built from it and other constants only, never
/// from what a person typed, which is why they may be `AssertSqlSafe`.
const COLUMNS: &str = r#"
    id,
    user_id,
    "name",
    "muscle_group",
    "notes",
    -- columns
    created_at,
    updated_at"#;

/// A `exercises` row as stored.
#[derive(sqlx::FromRow)]
struct StoredExercise {
    id: ExerciseId,
    user_id: UserId,
    name: String,
    muscle_group: Option<String>,
    notes: Option<String>,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl From<StoredExercise> for Exercise {
    fn from(row: StoredExercise) -> Exercise {
        Exercise {
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            muscle_group: row.muscle_group,
            notes: row.notes,
            // fields
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl ExerciseRepo for SqliteExerciseRepo {
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Exercise>, RepoError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM exercises WHERE user_id = ? ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
        );
        let rows = sqlx::query_as::<_, StoredExercise>(AssertSqlSafe(sql))
            .bind(user)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(Exercise::from).collect())
    }

    async fn get(&self, user: &UserId, id: ExerciseId) -> Result<Option<Exercise>, RepoError> {
        let sql = format!("SELECT {COLUMNS} FROM exercises WHERE user_id = ? AND id = ?");
        let row = sqlx::query_as::<_, StoredExercise>(AssertSqlSafe(sql))
            .bind(user)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(Exercise::from))
    }

    async fn insert(&self, user: &UserId, exercise: &Exercise) -> Result<(), RepoError> {
        sqlx::query(
            r#"INSERT INTO exercises (
                id,
                user_id,
                "name",
                "muscle_group",
                "notes",
                -- insert columns
                created_at,
                updated_at
            ) VALUES (
                ?,
                ?,
                ?,
                ?,
                ?,
                -- insert values
                ?,
                ?
            )"#,
        )
        .bind(exercise.id)
        .bind(user)
        .bind(&exercise.name)
        .bind(&exercise.muscle_group)
        .bind(&exercise.notes)
        // insert binds
        .bind(exercise.created_at)
        .bind(exercise.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn update(&self, user: &UserId, exercise: &Exercise) -> Result<bool, RepoError> {
        let done = sqlx::query(
            r#"UPDATE exercises SET
                "name" = ?,
                "muscle_group" = ?,
                "notes" = ?,
                -- update columns
                updated_at = ?
            WHERE user_id = ? AND id = ?"#,
        )
        .bind(&exercise.name)
        .bind(&exercise.muscle_group)
        .bind(&exercise.notes)
        // update binds
        .bind(exercise.updated_at)
        .bind(user)
        .bind(exercise.id)
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn delete(&self, user: &UserId, id: ExerciseId) -> Result<bool, RepoError> {
        let done = sqlx::query("DELETE FROM exercises WHERE user_id = ? AND id = ?")
            .bind(user)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(done.rows_affected() == 1)
    }
}

/// One exercise of `user`'s, stored, with the values of `sample_input` (its references
/// are stored first, each through its own repository's `sample`): the row the tests start from.
#[cfg(test)]
pub async fn sample(pool: &SqlitePool, user: &UserId) -> Result<Exercise, RepoError> {
    let now = crate::shared::clock::FixedClock::default().0;
    let input = crate::features::exercises::domain::exercise::sample_input();
    let exercise = Exercise {
        id: ExerciseId::new(),
        user_id: *user,
        name: input.name,
        muscle_group: input.muscle_group,
        notes: input.notes,
        // sample fields
        created_at: now,
        updated_at: now,
    };
    SqliteExerciseRepo::new(pool.clone())
        .insert(user, &exercise)
        .await?;
    Ok(exercise)
}

#[cfg(test)]
#[path = "sqlite_exercise_repo_test.rs"]
mod tests;
