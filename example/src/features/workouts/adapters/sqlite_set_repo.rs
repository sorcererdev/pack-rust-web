//! Sets in SQLite: the `sets` table, every statement scoped by
//! `user_id`.

use async_trait::async_trait;
use sqlx::{AssertSqlSafe, SqlitePool};
use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::set::Set;
use crate::features::workouts::domain::set::SetId;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::workouts::ports::set_repo::SetRepo;
use crate::shared::repo::RepoError;

pub struct SqliteSetRepo {
    pool: SqlitePool,
}

impl SqliteSetRepo {
    pub fn new(pool: SqlitePool) -> SqliteSetRepo {
        SqliteSetRepo { pool }
    }
}

/// The columns every SELECT reads. The fields' names are quoted, so a field may be named like
/// an SQL word (`group`, `order`). The SELECTs are built from it and other constants only, never
/// from what a person typed, which is why they may be `AssertSqlSafe`.
const COLUMNS: &str = r#"
    id,
    user_id,
    "workout_id",
    "exercise_id",
    "reps",
    "weight_kg",
    "rpe",
    -- columns
    created_at,
    updated_at"#;

/// A `sets` row as stored.
#[derive(sqlx::FromRow)]
struct StoredSet {
    id: SetId,
    user_id: UserId,
    workout_id: WorkoutId,
    exercise_id: ExerciseId,
    reps: i64,
    weight_kg: f64,
    rpe: Option<f64>,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl From<StoredSet> for Set {
    fn from(row: StoredSet) -> Set {
        Set {
            id: row.id,
            user_id: row.user_id,
            workout_id: row.workout_id,
            exercise_id: row.exercise_id,
            reps: row.reps,
            weight_kg: row.weight_kg,
            rpe: row.rpe,
            // fields
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl SetRepo for SqliteSetRepo {
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Set>, RepoError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM sets WHERE user_id = ? ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
        );
        let rows = sqlx::query_as::<_, StoredSet>(AssertSqlSafe(sql))
            .bind(user)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(Set::from).collect())
    }

    async fn get(&self, user: &UserId, id: SetId) -> Result<Option<Set>, RepoError> {
        let sql = format!("SELECT {COLUMNS} FROM sets WHERE user_id = ? AND id = ?");
        let row = sqlx::query_as::<_, StoredSet>(AssertSqlSafe(sql))
            .bind(user)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(Set::from))
    }

    async fn insert(&self, user: &UserId, set: &Set) -> Result<(), RepoError> {
        sqlx::query(
            r#"INSERT INTO sets (
                id,
                user_id,
                "workout_id",
                "exercise_id",
                "reps",
                "weight_kg",
                "rpe",
                -- insert columns
                created_at,
                updated_at
            ) VALUES (
                ?,
                ?,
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
        .bind(set.id)
        .bind(user)
        .bind(set.workout_id)
        .bind(set.exercise_id)
        .bind(set.reps)
        .bind(set.weight_kg)
        .bind(set.rpe)
        // insert binds
        .bind(set.created_at)
        .bind(set.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn update(&self, user: &UserId, set: &Set) -> Result<bool, RepoError> {
        let done = sqlx::query(
            r#"UPDATE sets SET
                "workout_id" = ?,
                "exercise_id" = ?,
                "reps" = ?,
                "weight_kg" = ?,
                "rpe" = ?,
                -- update columns
                updated_at = ?
            WHERE user_id = ? AND id = ?"#,
        )
        .bind(set.workout_id)
        .bind(set.exercise_id)
        .bind(set.reps)
        .bind(set.weight_kg)
        .bind(set.rpe)
        // update binds
        .bind(set.updated_at)
        .bind(user)
        .bind(set.id)
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn delete(&self, user: &UserId, id: SetId) -> Result<bool, RepoError> {
        let done = sqlx::query("DELETE FROM sets WHERE user_id = ? AND id = ?")
            .bind(user)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(done.rows_affected() == 1)
    }
}

/// One set of `user`'s, stored, with the values of `sample_input` (its references
/// are stored first, each through its own repository's `sample`): the row the tests start from.
#[cfg(test)]
pub async fn sample(pool: &SqlitePool, user: &UserId) -> Result<Set, RepoError> {
    let now = crate::shared::clock::FixedClock::default().0;
    let input = crate::features::workouts::domain::set::sample_input();
    let set = Set {
        id: SetId::new(),
        user_id: *user,
        workout_id: crate::features::workouts::adapters::sqlite_workout_repo::sample(pool, user).await?.id,
        exercise_id: crate::features::exercises::adapters::sqlite_exercise_repo::sample(pool, user).await?.id,
        reps: input.reps,
        weight_kg: input.weight_kg,
        rpe: input.rpe,
        // sample fields
        created_at: now,
        updated_at: now,
    };
    SqliteSetRepo::new(pool.clone())
        .insert(user, &set)
        .await?;
    Ok(set)
}

#[cfg(test)]
#[path = "sqlite_set_repo_test.rs"]
mod tests;
