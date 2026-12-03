//! Checklists in SQLite, a row per part: `checklists`, `sections`, `section_keywords`, `actions`.
//! A save writes the whole checklist in one transaction: its root's row, then its parts'
//! rows, replaced.
//! Checklist is shared: every person reads the same rows, so no statement names an owner.

use async_trait::async_trait;
use sqlx::{SqliteConnection, SqlitePool};

use crate::features::checklists::adapters::checklist_rows::*;
use crate::features::checklists::domain::checklist::Checklist;
use crate::features::checklists::domain::checklist::ChecklistId;
use crate::features::checklists::ports::checklist_repo::ChecklistRepo;
use crate::shared::repo::{RepoError, refused_delete};

pub struct SqliteChecklistRepo {
    pool: SqlitePool,
}

impl SqliteChecklistRepo {
    pub fn new(pool: SqlitePool) -> SqliteChecklistRepo {
        SqliteChecklistRepo { pool }
    }

    /// Writes the rows of one checklist in one transaction: the root's row (added, or
    /// written over the stored one), its parts' rows removed, then each part's rows added, parents
    /// first and in order. When any statement fails nothing is kept, and the stored
    /// checklist stays as it was.
    async fn save_rows(&self, rows: &ChecklistRows) -> Result<(), RepoError> {
        let mut transaction = self.pool.begin().await?;
        write_checklists_row(&mut transaction, &rows.checklists).await?;
        remove_sections(&mut transaction, &rows.checklists).await?;
        add_sections(&mut transaction, &rows.sections).await?;
        add_section_keywords(&mut transaction, &rows.section_keywords).await?;
        add_actions(&mut transaction, &rows.actions).await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Reads the rows of one checklist, the root's and then each part's, in one transaction
    /// so a save in between cannot mix two versions. `None` when there is no such root.
    async fn find_rows(&self, id: &ChecklistId) -> Result<Option<ChecklistRows>, RepoError> {
        let mut transaction = self.pool.begin().await?;
        let Some(checklists) = read_checklists_row(&mut transaction, id).await? else {
            return Ok(None);
        };
        let sections = read_sections(&mut transaction, id).await?;
        let section_keywords = read_section_keywords(&mut transaction, id).await?;
        let actions = read_actions(&mut transaction, id).await?;
        Ok(Some(ChecklistRows {
            checklists,
            sections,
            section_keywords,
            actions,
        }))
    }
}

#[async_trait]
impl ChecklistRepo for SqliteChecklistRepo {
    async fn find(&self, id: &ChecklistId) -> Result<Option<Checklist>, RepoError> {
        self.find_rows(id).await?.map(from_rows).transpose()
    }

    async fn list(&self) -> Result<Vec<Checklist>, RepoError> {
        let ids = read_checklists_ids(&self.pool).await?;
        // One read per checklist: fine while a list is short; a page of them would read
        // each table once instead.
        let mut found = Vec::with_capacity(ids.len());
        for id in ids {
            found.extend(self.find(&id).await?);
        }
        Ok(found)
    }

    async fn save(&self, checklist: &Checklist) -> Result<(), RepoError> {
        self.save_rows(&to_rows(checklist)).await
    }

    async fn delete(&self, id: &ChecklistId) -> Result<bool, RepoError> {
        // The parts' rows go with it (ON DELETE CASCADE).
        // spellbook:allow user-scoped-sql — Checklist is shared: every person reads it
        let statement = r#"
            DELETE FROM "checklists"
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
async fn write_checklists_row(
    connection: &mut SqliteConnection,
    row: &ChecklistRow,
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "checklists" ("id", "title", "tag_id")
        VALUES (?, ?, ?)
        ON CONFLICT ("id") DO UPDATE SET
            "id" = excluded."id", "title" = excluded."title", "tag_id" = excluded."tag_id""#;
    sqlx::query(statement)
        .bind(row.id)
        .bind(&row.title)
        .bind(row.tag_id)
        .execute(connection)
        .await?;
    Ok(())
}

/// Removes the root's `sections` rows; the rows under them go with them (ON DELETE CASCADE).
async fn remove_sections(
    connection: &mut SqliteConnection,
    root: &ChecklistRow,
) -> Result<(), RepoError> {
    // spellbook:allow user-scoped-sql — Checklist is shared: every person reads it
    let statement = r#"
        DELETE FROM "sections"
        WHERE "checklist_id" IN (
            SELECT "id" FROM "checklists" WHERE "id" = ?
        )"#;
    sqlx::query(statement)
        .bind(root.id)
        .execute(connection)
        .await?;
    Ok(())
}

/// Adds the `sections` rows, in the order given.
async fn add_sections(
    connection: &mut SqliteConnection,
    rows: &[SectionRow],
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "sections" ("id", "checklist_id", "position", "heading", "note", "time_box_present", "time_box_minutes", "time_box_strict")
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)"#;
    for row in rows {
        sqlx::query(statement)
            .bind(row.id)
            .bind(row.checklist_id)
            .bind(row.position)
            .bind(&row.heading)
            .bind(&row.note)
            .bind(row.time_box_present)
            .bind(row.time_box_minutes)
            .bind(row.time_box_strict)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Adds the `section_keywords` rows, in the order given.
async fn add_section_keywords(
    connection: &mut SqliteConnection,
    rows: &[SectionKeywordsRow],
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "section_keywords" ("id", "section_id", "position", "value")
        VALUES (?, ?, ?, ?)"#;
    for row in rows {
        sqlx::query(statement)
            .bind(row.id)
            .bind(row.section_id)
            .bind(row.position)
            .bind(&row.value)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Adds the `actions` rows, in the order given.
async fn add_actions(
    connection: &mut SqliteConnection,
    rows: &[ActionRow],
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "actions" ("id", "section_id", "position", "text", "check", "needs_kind", "needs_work_of_tag_id", "needs_supplies_amount_count", "needs_supplies_amount_unit")
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"#;
    for row in rows {
        sqlx::query(statement)
            .bind(row.id)
            .bind(row.section_id)
            .bind(row.position)
            .bind(&row.text)
            .bind(&row.check)
            .bind(&row.needs_kind)
            .bind(row.needs_work_of_tag_id)
            .bind(row.needs_supplies_amount_count)
            .bind(&row.needs_supplies_amount_unit)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// The ids of every checklists, newest first (an id grows with time).
async fn read_checklists_ids(pool: &SqlitePool) -> Result<Vec<ChecklistId>, RepoError> {
    // spellbook:allow user-scoped-sql — Checklist is shared: every person reads it
    let statement = r#"
        SELECT "id" FROM "checklists"
        ORDER BY "id" DESC"#;
    Ok(sqlx::query_scalar::<_, ChecklistId>(statement)
        .fetch_all(pool)
        .await?)
}

/// The root's row with this id.
async fn read_checklists_row(
    connection: &mut SqliteConnection,
    id: &ChecklistId,
) -> Result<Option<ChecklistRow>, RepoError> {
    // spellbook:allow user-scoped-sql — Checklist is shared: every person reads it
    let statement = r#"
        SELECT "id", "title", "tag_id"
        FROM "checklists"
        WHERE "id" = ?"#;
    Ok(sqlx::query_as::<_, ChecklistRow>(statement)
        .bind(id)
        .fetch_optional(connection)
        .await?)
}

/// The root's `sections` rows, reached from the root's row
/// through each parent's row, in list order: by position.
async fn read_sections(
    connection: &mut SqliteConnection,
    id: &ChecklistId,
) -> Result<Vec<SectionRow>, RepoError> {
    // spellbook:allow user-scoped-sql — Checklist is shared: every person reads it
    let statement = r#"
        SELECT "sections"."id", "sections"."checklist_id", "sections"."position", "sections"."heading", "sections"."note", "sections"."time_box_present", "sections"."time_box_minutes", "sections"."time_box_strict"
        FROM "checklists"
        JOIN "sections" ON "sections"."checklist_id" = "checklists"."id"
        WHERE "checklists"."id" = ?
        ORDER BY "sections"."position""#;
    Ok(sqlx::query_as::<_, SectionRow>(statement)
        .bind(id)
        .fetch_all(connection)
        .await?)
}

/// The root's `section_keywords` rows, reached from the root's row
/// through each parent's row, in list order: by each parent's position, then their own.
async fn read_section_keywords(
    connection: &mut SqliteConnection,
    id: &ChecklistId,
) -> Result<Vec<SectionKeywordsRow>, RepoError> {
    // spellbook:allow user-scoped-sql — Checklist is shared: every person reads it
    let statement = r#"
        SELECT "section_keywords"."id", "section_keywords"."section_id", "section_keywords"."position", "section_keywords"."value"
        FROM "checklists"
        JOIN "sections" ON "sections"."checklist_id" = "checklists"."id"
        JOIN "section_keywords" ON "section_keywords"."section_id" = "sections"."id"
        WHERE "checklists"."id" = ?
        ORDER BY "sections"."position", "section_keywords"."position""#;
    Ok(sqlx::query_as::<_, SectionKeywordsRow>(statement)
        .bind(id)
        .fetch_all(connection)
        .await?)
}

/// The root's `actions` rows, reached from the root's row
/// through each parent's row, in list order: by each parent's position, then their own.
async fn read_actions(
    connection: &mut SqliteConnection,
    id: &ChecklistId,
) -> Result<Vec<ActionRow>, RepoError> {
    // spellbook:allow user-scoped-sql — Checklist is shared: every person reads it
    let statement = r#"
        SELECT "actions"."id", "actions"."section_id", "actions"."position", "actions"."text", "actions"."check", "actions"."needs_kind", "actions"."needs_work_of_tag_id", "actions"."needs_supplies_amount_count", "actions"."needs_supplies_amount_unit"
        FROM "checklists"
        JOIN "sections" ON "sections"."checklist_id" = "checklists"."id"
        JOIN "actions" ON "actions"."section_id" = "sections"."id"
        WHERE "checklists"."id" = ?
        ORDER BY "sections"."position", "actions"."position""#;
    Ok(sqlx::query_as::<_, ActionRow>(statement)
        .bind(id)
        .fetch_all(connection)
        .await?)
}

/// One checklist, made by `full_sample` and not saved: each root it points at is stored
/// first, through that root's own `stored_sample`.
#[cfg(test)]
pub async fn unsaved_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Checklist, RepoError> {
    Ok(full_sample(
        crate::features::tags::adapters::sqlite_tag_repo::stored_sample(pool, owner)
            .await?
            .id,
        crate::features::tags::adapters::sqlite_tag_repo::stored_sample(pool, owner)
            .await?
            .id,
    ))
}

/// One checklist stored, with everything it points at: the row other
/// tests start from (`unsaved_sample`, saved).
#[cfg(test)]
pub async fn stored_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Checklist, RepoError> {
    let checklist = unsaved_sample(pool, owner).await?;
    SqliteChecklistRepo::new(pool.clone())
        .save(&checklist)
        .await?;
    Ok(checklist)
}

/// Stores a row of another table that names this checklist and does not go with it (no `ON
/// DELETE CASCADE`), so deleting the checklist is refused: what a test of a refused delete
/// needs. It names the table and key column as they were approved (`checklists`).
#[cfg(test)]
pub async fn a_row_naming(pool: &SqlitePool, id: &ChecklistId) -> Result<(), RepoError> {
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS "rows_naming_checklists" ("named" TEXT NOT NULL REFERENCES "checklists" ("id"))"#,
    )
    .execute(pool)
    .await?;
    sqlx::query(r#"INSERT INTO "rows_naming_checklists" ("named") VALUES (?)"#)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
#[path = "sqlite_checklist_repo_test.rs"]
mod tests;
