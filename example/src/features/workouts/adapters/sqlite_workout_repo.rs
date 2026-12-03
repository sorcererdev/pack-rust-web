//! Workouts in SQLite, a row per part: `workouts`, `entries`, `sets`.
//! A save writes the whole workout in one transaction: its root's row, then its parts'
//! rows, replaced.
//! Every statement is scoped by the owner, a part's through its root's row.

use async_trait::async_trait;
use sqlx::{SqliteConnection, SqlitePool};

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::adapters::workout_rows::*;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::{RepoError, refused_delete};

pub struct SqliteWorkoutRepo {
    pool: SqlitePool,
}

impl SqliteWorkoutRepo {
    pub fn new(pool: SqlitePool) -> SqliteWorkoutRepo {
        SqliteWorkoutRepo { pool }
    }

    /// Writes the rows of one workout in one transaction: the root's row (added, or
    /// written over the stored one), its parts' rows removed, then each part's rows added, parents
    /// first and in order. When any statement fails nothing is kept, and the stored
    /// workout stays as it was.
    async fn save_rows(&self, rows: &WorkoutRows) -> Result<(), RepoError> {
        let mut transaction = self.pool.begin().await?;
        write_workouts_row(&mut transaction, &rows.workouts).await?;
        remove_entries(&mut transaction, &rows.workouts).await?;
        add_entries(&mut transaction, &rows.entries).await?;
        add_sets(&mut transaction, &rows.sets).await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Reads the rows of one workout, the root's and then each part's, in one transaction
    /// so a save in between cannot mix two versions. `None` when there is no such root, or it is
    /// another person's.
    async fn find_rows(
        &self,
        owner: &UserId,
        id: &WorkoutId,
    ) -> Result<Option<WorkoutRows>, RepoError> {
        let mut transaction = self.pool.begin().await?;
        let Some(workouts) = read_workouts_row(&mut transaction, owner, id).await? else {
            return Ok(None);
        };
        let entries = read_entries(&mut transaction, owner, id).await?;
        let sets = read_sets(&mut transaction, owner, id).await?;
        Ok(Some(WorkoutRows {
            workouts,
            entries,
            sets,
        }))
    }
}

#[async_trait]
impl WorkoutRepo for SqliteWorkoutRepo {
    async fn find(&self, owner: &UserId, id: &WorkoutId) -> Result<Option<Workout>, RepoError> {
        self.find_rows(owner, id).await?.map(from_rows).transpose()
    }

    async fn list(&self, owner: &UserId) -> Result<Vec<Workout>, RepoError> {
        let ids = read_workouts_ids(&self.pool, owner).await?;
        // One read per workout: fine while a person's list is short; a page of them would
        // read each table once instead.
        let mut found = Vec::with_capacity(ids.len());
        for id in ids {
            found.extend(self.find(owner, &id).await?);
        }
        Ok(found)
    }

    async fn save(&self, workout: &Workout) -> Result<(), RepoError> {
        self.save_rows(&to_rows(workout)).await
    }

    async fn delete(&self, owner: &UserId, id: &WorkoutId) -> Result<bool, RepoError> {
        // The parts' rows go with it (ON DELETE CASCADE).
        let statement = r#"
            DELETE FROM "workouts"
            WHERE "id" = ? AND "owner_id" = ?"#;
        let done = sqlx::query(statement)
            .bind(id)
            .bind(owner)
            .execute(&self.pool)
            .await
            .map_err(refused_delete)?;
        Ok(done.rows_affected() == 1)
    }
}

/// Adds the root's row, or writes it over the stored one with the same id.
/// The stored row must be the same owner's: another person's is `RepoError::Conflict` naming the
/// key and the owner column, and is left as it was.
async fn write_workouts_row(
    connection: &mut SqliteConnection,
    row: &WorkoutRow,
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "workouts" ("id", "owner_id", "performed_on")
        VALUES (?, ?, ?)
        ON CONFLICT ("id") DO UPDATE SET
            "id" = excluded."id", "owner_id" = excluded."owner_id", "performed_on" = excluded."performed_on"
        WHERE "workouts"."owner_id" = excluded."owner_id""#;
    let done = sqlx::query(statement)
        .bind(row.id)
        .bind(row.owner_id)
        .bind(row.performed_on)
        .execute(connection)
        .await?;
    if done.rows_affected() == 0 {
        return Err(RepoError::Conflict(vec![
            "id".to_string(),
            "owner_id".to_string(),
        ]));
    }
    Ok(())
}

/// Removes the root's `entries` rows; the rows under them go with them (ON DELETE CASCADE).
async fn remove_entries(
    connection: &mut SqliteConnection,
    root: &WorkoutRow,
) -> Result<(), RepoError> {
    let statement = r#"
        DELETE FROM "entries"
        WHERE "workout_id" IN (
            SELECT "id" FROM "workouts" WHERE "id" = ? AND "owner_id" = ?
        )"#;
    sqlx::query(statement)
        .bind(root.id)
        .bind(root.owner_id)
        .execute(connection)
        .await?;
    Ok(())
}

/// Adds the `entries` rows, in the order given.
async fn add_entries(
    connection: &mut SqliteConnection,
    rows: &[EntryRow],
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "entries" ("id", "workout_id", "position", "exercise_id")
        VALUES (?, ?, ?, ?)"#;
    for row in rows {
        sqlx::query(statement)
            .bind(row.id)
            .bind(row.workout_id)
            .bind(row.position)
            .bind(row.exercise_id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Adds the `sets` rows, in the order given.
async fn add_sets(connection: &mut SqliteConnection, rows: &[SetRow]) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "sets" ("id", "entry_id", "position", "reps", "weight")
        VALUES (?, ?, ?, ?, ?)"#;
    for row in rows {
        sqlx::query(statement)
            .bind(row.id)
            .bind(row.entry_id)
            .bind(row.position)
            .bind(row.reps)
            .bind(row.weight)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// The ids of the owner's workouts, newest first (an id grows with time).
async fn read_workouts_ids(pool: &SqlitePool, owner: &UserId) -> Result<Vec<WorkoutId>, RepoError> {
    let statement = r#"
        SELECT "id" FROM "workouts" WHERE "owner_id" = ?
        ORDER BY "id" DESC"#;
    Ok(sqlx::query_scalar::<_, WorkoutId>(statement)
        .bind(owner)
        .fetch_all(pool)
        .await?)
}

/// The root's row with this id, when it is the owner's.
async fn read_workouts_row(
    connection: &mut SqliteConnection,
    owner: &UserId,
    id: &WorkoutId,
) -> Result<Option<WorkoutRow>, RepoError> {
    let statement = r#"
        SELECT "id", "owner_id", "performed_on"
        FROM "workouts"
        WHERE "id" = ? AND "owner_id" = ?"#;
    Ok(sqlx::query_as::<_, WorkoutRow>(statement)
        .bind(id)
        .bind(owner)
        .fetch_optional(connection)
        .await?)
}

/// The root's `entries` rows, when the root is the owner's, reached from the root's row
/// through each parent's row, in list order: by position.
async fn read_entries(
    connection: &mut SqliteConnection,
    owner: &UserId,
    id: &WorkoutId,
) -> Result<Vec<EntryRow>, RepoError> {
    let statement = r#"
        SELECT "entries"."id", "entries"."workout_id", "entries"."position", "entries"."exercise_id"
        FROM "workouts"
        JOIN "entries" ON "entries"."workout_id" = "workouts"."id"
        WHERE "workouts"."id" = ? AND "workouts"."owner_id" = ?
        ORDER BY "entries"."position""#;
    Ok(sqlx::query_as::<_, EntryRow>(statement)
        .bind(id)
        .bind(owner)
        .fetch_all(connection)
        .await?)
}

/// The root's `sets` rows, when the root is the owner's, reached from the root's row
/// through each parent's row, in list order: by each parent's position, then their own.
async fn read_sets(
    connection: &mut SqliteConnection,
    owner: &UserId,
    id: &WorkoutId,
) -> Result<Vec<SetRow>, RepoError> {
    let statement = r#"
        SELECT "sets"."id", "sets"."entry_id", "sets"."position", "sets"."reps", "sets"."weight"
        FROM "workouts"
        JOIN "entries" ON "entries"."workout_id" = "workouts"."id"
        JOIN "sets" ON "sets"."entry_id" = "entries"."id"
        WHERE "workouts"."id" = ? AND "workouts"."owner_id" = ?
        ORDER BY "entries"."position", "sets"."position""#;
    Ok(sqlx::query_as::<_, SetRow>(statement)
        .bind(id)
        .bind(owner)
        .fetch_all(connection)
        .await?)
}

/// One workout, made by `full_sample` and not saved: each root it points at is stored
/// first, through that root's own `stored_sample`, and it belongs to `owner`.
#[cfg(test)]
pub async fn unsaved_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Workout, RepoError> {
    Ok(full_sample(
        *owner,
        crate::features::exercises::adapters::sqlite_exercise_repo::stored_sample(pool, owner)
            .await?
            .id,
    ))
}

/// One workout stored for `owner`, with everything it points at: the row other
/// tests start from (`unsaved_sample`, saved).
#[cfg(test)]
pub async fn stored_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Workout, RepoError> {
    let workout = unsaved_sample(pool, owner).await?;
    SqliteWorkoutRepo::new(pool.clone()).save(&workout).await?;
    Ok(workout)
}

/// Stores a row of another table that names this workout and does not go with it (no `ON
/// DELETE CASCADE`), so deleting the workout is refused: what a test of a refused delete
/// needs. It names the table and key column as they were approved (`workouts`).
#[cfg(test)]
pub async fn a_row_naming(pool: &SqlitePool, id: &WorkoutId) -> Result<(), RepoError> {
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS "rows_naming_workouts" ("named" TEXT NOT NULL REFERENCES "workouts" ("id"))"#,
    )
    .execute(pool)
    .await?;
    sqlx::query(r#"INSERT INTO "rows_naming_workouts" ("named") VALUES (?)"#)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
#[path = "sqlite_workout_repo_test.rs"]
mod tests;
