//! Bodyweight in SQLite: the `bodyweight` table, every statement scoped by
//! `user_id`.

use async_trait::async_trait;
use sqlx::{AssertSqlSafe, SqlitePool};
use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::domain::weigh_in::WeighIn;
use crate::features::bodyweight::domain::weigh_in::WeighInId;
use crate::features::bodyweight::ports::weigh_in_repo::WeighInRepo;
use crate::shared::repo::RepoError;

pub struct SqliteWeighInRepo {
    pool: SqlitePool,
}

impl SqliteWeighInRepo {
    pub fn new(pool: SqlitePool) -> SqliteWeighInRepo {
        SqliteWeighInRepo { pool }
    }
}

/// The columns every SELECT reads. The fields' names are quoted, so a field may be named like
/// an SQL word (`group`, `order`). The SELECTs are built from it and other constants only, never
/// from what a person typed, which is why they may be `AssertSqlSafe`.
const COLUMNS: &str = r#"
    id,
    user_id,
    "measured_on",
    "kg",
    "note",
    "fasted",
    -- columns
    created_at,
    updated_at"#;

/// A `bodyweight` row as stored.
#[derive(sqlx::FromRow)]
struct StoredWeighIn {
    id: WeighInId,
    user_id: UserId,
    measured_on: time::Date,
    kg: f64,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
    note: Option<String>,
    fasted: bool,
}

impl From<StoredWeighIn> for WeighIn {
    fn from(row: StoredWeighIn) -> WeighIn {
        WeighIn {
            id: row.id,
            user_id: row.user_id,
            measured_on: row.measured_on,
            kg: row.kg,
            note: row.note,
            fasted: row.fasted,
            // fields
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl WeighInRepo for SqliteWeighInRepo {
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<WeighIn>, RepoError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM bodyweight WHERE user_id = ? ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
        );
        let rows = sqlx::query_as::<_, StoredWeighIn>(AssertSqlSafe(sql))
            .bind(user)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(WeighIn::from).collect())
    }

    async fn get(&self, user: &UserId, id: WeighInId) -> Result<Option<WeighIn>, RepoError> {
        let sql = format!("SELECT {COLUMNS} FROM bodyweight WHERE user_id = ? AND id = ?");
        let row = sqlx::query_as::<_, StoredWeighIn>(AssertSqlSafe(sql))
            .bind(user)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(WeighIn::from))
    }

    async fn insert(&self, user: &UserId, weigh_in: &WeighIn) -> Result<(), RepoError> {
        sqlx::query(
            r#"INSERT INTO bodyweight (
                id,
                user_id,
                "measured_on",
                "kg",
                "note",
                "fasted",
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
                -- insert values
                ?,
                ?
            )"#,
        )
        .bind(weigh_in.id)
        .bind(user)
        .bind(weigh_in.measured_on)
        .bind(weigh_in.kg)
        .bind(&weigh_in.note)
        .bind(weigh_in.fasted)
        // insert binds
        .bind(weigh_in.created_at)
        .bind(weigh_in.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn update(&self, user: &UserId, weigh_in: &WeighIn) -> Result<bool, RepoError> {
        let done = sqlx::query(
            r#"UPDATE bodyweight SET
                "measured_on" = ?,
                "kg" = ?,
                "note" = ?,
                "fasted" = ?,
                -- update columns
                updated_at = ?
            WHERE user_id = ? AND id = ?"#,
        )
        .bind(weigh_in.measured_on)
        .bind(weigh_in.kg)
        .bind(&weigh_in.note)
        .bind(weigh_in.fasted)
        // update binds
        .bind(weigh_in.updated_at)
        .bind(user)
        .bind(weigh_in.id)
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn delete(&self, user: &UserId, id: WeighInId) -> Result<bool, RepoError> {
        let done = sqlx::query("DELETE FROM bodyweight WHERE user_id = ? AND id = ?")
            .bind(user)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(done.rows_affected() == 1)
    }
}

/// One weigh in of `user`'s, stored, with the values of `sample_input` (its references
/// are stored first, each through its own repository's `sample`): the row the tests start from.
#[cfg(test)]
pub async fn sample(pool: &SqlitePool, user: &UserId) -> Result<WeighIn, RepoError> {
    let now = crate::shared::clock::FixedClock::default().0;
    let input = crate::features::bodyweight::domain::weigh_in::sample_input();
    let weigh_in = WeighIn {
        id: WeighInId::new(),
        user_id: *user,
        measured_on: input.measured_on,
        kg: input.kg,
        note: input.note,
        fasted: input.fasted,
        // sample fields
        created_at: now,
        updated_at: now,
    };
    SqliteWeighInRepo::new(pool.clone())
        .insert(user, &weigh_in)
        .await?;
    Ok(weigh_in)
}

#[cfg(test)]
#[path = "sqlite_weigh_in_repo_test.rs"]
mod tests;
