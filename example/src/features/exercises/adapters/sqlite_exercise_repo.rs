//! Exercises in SQLite, a row per part: `exercises`.
//! A save writes the whole exercise in one transaction: its root's row, then its parts'
//! rows, replaced.
//! Exercise is shared: every person reads the same rows, so no statement names an owner.

use async_trait::async_trait;
use sqlx::{SqliteConnection, SqlitePool};

use crate::features::exercises::adapters::exercise_rows::*;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::{RepoError, refused_delete};

pub struct SqliteExerciseRepo {
    pool: SqlitePool,
}

impl SqliteExerciseRepo {
    pub fn new(pool: SqlitePool) -> SqliteExerciseRepo {
        SqliteExerciseRepo { pool }
    }

    /// Writes the rows of one exercise in one transaction: the root's row (added, or
    /// written over the stored one), its parts' rows removed, then each part's rows added, parents
    /// first and in order. When any statement fails nothing is kept, and the stored
    /// exercise stays as it was.
    async fn save_rows(&self, rows: &ExerciseRows) -> Result<(), RepoError> {
        let mut transaction = self.pool.begin().await?;
        write_exercises_row(&mut transaction, &rows.exercises).await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Reads the rows of one exercise, the root's and then each part's, in one transaction
    /// so a save in between cannot mix two versions. `None` when there is no such root.
    async fn find_rows(&self, id: &ExerciseId) -> Result<Option<ExerciseRows>, RepoError> {
        let mut transaction = self.pool.begin().await?;
        let Some(exercises) = read_exercises_row(&mut transaction, id).await? else {
            return Ok(None);
        };
        Ok(Some(ExerciseRows { exercises }))
    }
}

#[async_trait]
impl ExerciseRepo for SqliteExerciseRepo {
    async fn find(&self, id: &ExerciseId) -> Result<Option<Exercise>, RepoError> {
        self.find_rows(id).await?.map(from_rows).transpose()
    }

    async fn list(&self) -> Result<Vec<Exercise>, RepoError> {
        let ids = read_exercises_ids(&self.pool).await?;
        // One read per exercise: fine while a list is short; a page of them would read
        // each table once instead.
        let mut found = Vec::with_capacity(ids.len());
        for id in ids {
            found.extend(self.find(&id).await?);
        }
        Ok(found)
    }

    async fn save(&self, exercise: &Exercise) -> Result<(), RepoError> {
        self.save_rows(&to_rows(exercise)).await
    }

    async fn delete(&self, id: &ExerciseId) -> Result<bool, RepoError> {
        // The parts' rows go with it (ON DELETE CASCADE).
        // spellbook:allow user-scoped-sql — Exercise is shared: every person reads it
        let statement = r#"
            DELETE FROM "exercises"
            WHERE "id" = ?"#;
        let done = sqlx::query(statement)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(refused_delete)?;
        Ok(done.rows_affected() == 1)
    }
}

/// Adds the root's row, or writes it over the stored one with the same id.
async fn write_exercises_row(
    connection: &mut SqliteConnection,
    row: &ExerciseRow,
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "exercises" ("id", "name", "added_on")
        VALUES (?, ?, ?)
        ON CONFLICT ("id") DO UPDATE SET
            "id" = excluded."id", "name" = excluded."name", "added_on" = excluded."added_on""#;
    sqlx::query(statement)
        .bind(row.id)
        .bind(&row.name)
        .bind(row.added_on)
        .execute(connection)
        .await?;
    Ok(())
}

/// The ids of every exercises, newest first (an id grows with time).
async fn read_exercises_ids(pool: &SqlitePool) -> Result<Vec<ExerciseId>, RepoError> {
    // spellbook:allow user-scoped-sql — Exercise is shared: every person reads it
    let statement = r#"
        SELECT "id" FROM "exercises"
        ORDER BY "id" DESC"#;
    Ok(sqlx::query_scalar::<_, ExerciseId>(statement)
        .fetch_all(pool)
        .await?)
}

/// The root's row with this id.
async fn read_exercises_row(
    connection: &mut SqliteConnection,
    id: &ExerciseId,
) -> Result<Option<ExerciseRow>, RepoError> {
    // spellbook:allow user-scoped-sql — Exercise is shared: every person reads it
    let statement = r#"
        SELECT "id", "name", "added_on"
        FROM "exercises"
        WHERE "id" = ?"#;
    Ok(sqlx::query_as::<_, ExerciseRow>(statement)
        .bind(id)
        .fetch_optional(connection)
        .await?)
}

/// One exercise, made by `full_sample` and not saved: each root it points at is stored
/// first, through that root's own `stored_sample`.
#[cfg(test)]
pub async fn unsaved_sample(
    _pool: &SqlitePool,
    _owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Exercise, RepoError> {
    Ok(full_sample())
}

/// One exercise stored, with everything it points at: the row other
/// tests start from (`unsaved_sample`, saved).
#[cfg(test)]
pub async fn stored_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Exercise, RepoError> {
    let exercise = unsaved_sample(pool, owner).await?;
    SqliteExerciseRepo::new(pool.clone())
        .save(&exercise)
        .await?;
    Ok(exercise)
}

/// Stores a row of another table that names this exercise and does not go with it (no `ON
/// DELETE CASCADE`), so deleting the exercise is refused: what a test of a refused delete
/// needs. It names the table and key column as they were approved (`exercises`).
#[cfg(test)]
pub async fn a_row_naming(pool: &SqlitePool, id: &ExerciseId) -> Result<(), RepoError> {
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS "rows_naming_exercises" ("named" TEXT NOT NULL REFERENCES "exercises" ("id"))"#,
    )
    .execute(pool)
    .await?;
    sqlx::query(r#"INSERT INTO "rows_naming_exercises" ("named") VALUES (?)"#)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
#[path = "sqlite_exercise_repo_test.rs"]
mod tests;
