//! Workouts in SQLite: the `workouts` table, every statement scoped by
//! `user_id`.

use async_trait::async_trait;
use sqlx::{AssertSqlSafe, SqlitePool};
use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

pub struct SqliteWorkoutRepo {
    pool: SqlitePool,
}

impl SqliteWorkoutRepo {
    pub fn new(pool: SqlitePool) -> SqliteWorkoutRepo {
        SqliteWorkoutRepo { pool }
    }
}

/// The columns every SELECT reads. The fields' names are quoted, so a field may be named like
/// an SQL word (`group`, `order`). The SELECTs are built from it and other constants only, never
/// from what a person typed, which is why they may be `AssertSqlSafe`.
const COLUMNS: &str = r#"
    id,
    user_id,
    "performed_on",
    "started_at",
    "notes",
    -- columns
    created_at,
    updated_at"#;

/// A `workouts` row as stored.
#[derive(sqlx::FromRow)]
struct StoredWorkout {
    id: WorkoutId,
    user_id: UserId,
    performed_on: time::Date,
    started_at: Option<time::OffsetDateTime>,
    notes: Option<String>,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl From<StoredWorkout> for Workout {
    fn from(row: StoredWorkout) -> Workout {
        Workout {
            id: row.id,
            user_id: row.user_id,
            performed_on: row.performed_on,
            started_at: row.started_at,
            notes: row.notes,
            // fields
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl WorkoutRepo for SqliteWorkoutRepo {
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Workout>, RepoError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM workouts WHERE user_id = ? ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
        );
        let rows = sqlx::query_as::<_, StoredWorkout>(AssertSqlSafe(sql))
            .bind(user)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(Workout::from).collect())
    }

    async fn get(&self, user: &UserId, id: WorkoutId) -> Result<Option<Workout>, RepoError> {
        let sql = format!("SELECT {COLUMNS} FROM workouts WHERE user_id = ? AND id = ?");
        let row = sqlx::query_as::<_, StoredWorkout>(AssertSqlSafe(sql))
            .bind(user)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(Workout::from))
    }

    async fn insert(&self, user: &UserId, workout: &Workout) -> Result<(), RepoError> {
        sqlx::query(
            r#"INSERT INTO workouts (
                id,
                user_id,
                "performed_on",
                "started_at",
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
        .bind(workout.id)
        .bind(user)
        .bind(workout.performed_on)
        .bind(workout.started_at)
        .bind(&workout.notes)
        // insert binds
        .bind(workout.created_at)
        .bind(workout.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn update(&self, user: &UserId, workout: &Workout) -> Result<bool, RepoError> {
        let done = sqlx::query(
            r#"UPDATE workouts SET
                "performed_on" = ?,
                "started_at" = ?,
                "notes" = ?,
                -- update columns
                updated_at = ?
            WHERE user_id = ? AND id = ?"#,
        )
        .bind(workout.performed_on)
        .bind(workout.started_at)
        .bind(&workout.notes)
        // update binds
        .bind(workout.updated_at)
        .bind(user)
        .bind(workout.id)
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn delete(&self, user: &UserId, id: WorkoutId) -> Result<bool, RepoError> {
        let done = sqlx::query("DELETE FROM workouts WHERE user_id = ? AND id = ?")
            .bind(user)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(done.rows_affected() == 1)
    }
}

/// A workout of `user`'s, stored, with the sample value of each field (its references
/// are stored first, each through its own repository's `sample`): the row the tests start from.
#[cfg(test)]
pub async fn sample(pool: &SqlitePool, user: &UserId) -> Result<Workout, RepoError> {
    let now = crate::shared::clock::FixedClock::default().0;
    let workout = Workout {
        id: WorkoutId::new(),
        user_id: *user,
        performed_on: time::macros::date!(2026 - 11 - 27),
        started_at: Some(time::macros::datetime!(2026-11-27 18:30 UTC)),
        notes: Some(crate::shared::test::sample_text()),
        // sample fields
        created_at: now,
        updated_at: now,
    };
    SqliteWorkoutRepo::new(pool.clone())
        .insert(user, &workout)
        .await?;
    Ok(workout)
}

#[cfg(test)]
#[path = "sqlite_workout_repo_test.rs"]
mod tests;
