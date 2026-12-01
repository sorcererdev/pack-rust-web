//! Notes in SQLite, a row per part: `notes`.
//! A save writes the whole note in one transaction: its root's row, then its parts'
//! rows, replaced.
//! Every statement is scoped by the owner, a part's through its root's row.

use async_trait::async_trait;
use sqlx::{SqliteConnection, SqlitePool};

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::adapters::note_rows::*;
use crate::features::notes::domain::note::Note;
use crate::features::notes::domain::note::NoteId;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::shared::repo::{RepoError, refused_delete};

pub struct SqliteNoteRepo {
    pool: SqlitePool,
}

impl SqliteNoteRepo {
    pub fn new(pool: SqlitePool) -> SqliteNoteRepo {
        SqliteNoteRepo { pool }
    }

    /// Writes the rows of one note in one transaction: the root's row (added, or
    /// written over the stored one), its parts' rows removed, then each part's rows added, parents
    /// first and in order. When any statement fails nothing is kept, and the stored
    /// note stays as it was.
    async fn save_rows(&self, rows: &NoteRows) -> Result<(), RepoError> {
        let mut transaction = self.pool.begin().await?;
        write_notes_row(&mut transaction, &rows.notes).await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Reads the rows of one note, the root's and then each part's, in one transaction
    /// so a save in between cannot mix two versions. `None` when there is no such root, or it is
    /// another person's.
    async fn find_rows(&self, owner: &UserId, id: &NoteId) -> Result<Option<NoteRows>, RepoError> {
        let mut transaction = self.pool.begin().await?;
        let Some(notes) = read_notes_row(&mut transaction, owner, id).await? else {
            return Ok(None);
        };
        Ok(Some(NoteRows { notes }))
    }
}

#[async_trait]
impl NoteRepo for SqliteNoteRepo {
    async fn find(&self, owner: &UserId, id: &NoteId) -> Result<Option<Note>, RepoError> {
        self.find_rows(owner, id).await?.map(from_rows).transpose()
    }

    async fn list(&self, owner: &UserId) -> Result<Vec<Note>, RepoError> {
        let ids = read_notes_ids(&self.pool, owner).await?;
        // One read per note: fine while a person's list is short; a page of them would
        // read each table once instead.
        let mut found = Vec::with_capacity(ids.len());
        for id in ids {
            found.extend(self.find(owner, &id).await?);
        }
        Ok(found)
    }

    async fn save(&self, note: &Note) -> Result<(), RepoError> {
        self.save_rows(&to_rows(note)).await
    }

    async fn delete(&self, owner: &UserId, id: &NoteId) -> Result<bool, RepoError> {
        // The parts' rows go with it (ON DELETE CASCADE).
        let statement = r#"
            DELETE FROM "notes"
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
async fn write_notes_row(
    connection: &mut SqliteConnection,
    row: &NoteRow,
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "notes" ("id", "owner_id", "text", "list_id")
        VALUES (?, ?, ?, ?)
        ON CONFLICT ("id") DO UPDATE SET
            "id" = excluded."id", "owner_id" = excluded."owner_id", "text" = excluded."text", "list_id" = excluded."list_id"
        WHERE "notes"."owner_id" = excluded."owner_id""#;
    let done = sqlx::query(statement)
        .bind(row.id)
        .bind(row.owner_id)
        .bind(&row.text)
        .bind(row.list_id)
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

/// The ids of the owner's notes, newest first (an id grows with time).
async fn read_notes_ids(pool: &SqlitePool, owner: &UserId) -> Result<Vec<NoteId>, RepoError> {
    let statement = r#"
        SELECT "id" FROM "notes" WHERE "owner_id" = ?
        ORDER BY "id" DESC"#;
    Ok(sqlx::query_scalar::<_, NoteId>(statement)
        .bind(owner)
        .fetch_all(pool)
        .await?)
}

/// The root's row with this id, when it is the owner's.
async fn read_notes_row(
    connection: &mut SqliteConnection,
    owner: &UserId,
    id: &NoteId,
) -> Result<Option<NoteRow>, RepoError> {
    let statement = r#"
        SELECT "id", "owner_id", "text", "list_id"
        FROM "notes"
        WHERE "id" = ? AND "owner_id" = ?"#;
    Ok(sqlx::query_as::<_, NoteRow>(statement)
        .bind(id)
        .bind(owner)
        .fetch_optional(connection)
        .await?)
}

/// One note, made by `full_sample` and not saved: each root it points at is stored
/// first, through that root's own `stored_sample`, and it belongs to `owner`.
#[cfg(test)]
pub async fn unsaved_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Note, RepoError> {
    Ok(full_sample(
        *owner,
        crate::features::todos::adapters::sqlite_todo_list_repo::stored_sample(pool, owner)
            .await?
            .id(),
    ))
}

/// One note stored for `owner`, with everything it points at: the row other
/// tests start from (`unsaved_sample`, saved).
#[cfg(test)]
pub async fn stored_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Note, RepoError> {
    let note = unsaved_sample(pool, owner).await?;
    SqliteNoteRepo::new(pool.clone()).save(&note).await?;
    Ok(note)
}

/// Stores a row of another table that names this note and does not go with it (no `ON
/// DELETE CASCADE`), so deleting the note is refused: what a test of a refused delete
/// needs. It names the table and key column as they were approved (`notes`).
#[cfg(test)]
pub async fn a_row_naming(pool: &SqlitePool, id: &NoteId) -> Result<(), RepoError> {
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS "rows_naming_notes" ("named" TEXT NOT NULL REFERENCES "notes" ("id"))"#,
    )
    .execute(pool)
    .await?;
    sqlx::query(r#"INSERT INTO "rows_naming_notes" ("named") VALUES (?)"#)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
#[path = "sqlite_note_repo_test.rs"]
mod tests;
