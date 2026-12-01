//! Tags in SQLite, a row per part: `tags`.
//! A save writes the whole tag in one transaction: its root's row, then its parts'
//! rows, replaced.
//! Tag is shared: every person reads the same rows, so no statement names an owner.

use async_trait::async_trait;
use sqlx::{SqliteConnection, SqlitePool};

use crate::features::tags::adapters::tag_rows::*;
use crate::features::tags::domain::tag::Tag;
use crate::features::tags::domain::tag::TagId;
use crate::features::tags::ports::tag_repo::TagRepo;
use crate::shared::repo::{RepoError, refused_delete};

pub struct SqliteTagRepo {
    pool: SqlitePool,
}

impl SqliteTagRepo {
    pub fn new(pool: SqlitePool) -> SqliteTagRepo {
        SqliteTagRepo { pool }
    }

    /// Writes the rows of one tag in one transaction: the root's row (added, or
    /// written over the stored one), its parts' rows removed, then each part's rows added, parents
    /// first and in order. When any statement fails nothing is kept, and the stored
    /// tag stays as it was.
    async fn save_rows(&self, rows: &TagRows) -> Result<(), RepoError> {
        let mut transaction = self.pool.begin().await?;
        write_tags_row(&mut transaction, &rows.tags).await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Reads the rows of one tag, the root's and then each part's, in one transaction
    /// so a save in between cannot mix two versions. `None` when there is no such root.
    async fn find_rows(&self, id: &TagId) -> Result<Option<TagRows>, RepoError> {
        let mut transaction = self.pool.begin().await?;
        let Some(tags) = read_tags_row(&mut transaction, id).await? else {
            return Ok(None);
        };
        Ok(Some(TagRows { tags }))
    }
}

#[async_trait]
impl TagRepo for SqliteTagRepo {
    async fn find(&self, id: &TagId) -> Result<Option<Tag>, RepoError> {
        self.find_rows(id).await?.map(from_rows).transpose()
    }

    async fn list(&self) -> Result<Vec<Tag>, RepoError> {
        let ids = read_tags_ids(&self.pool).await?;
        // One read per tag: fine while a list is short; a page of them would read
        // each table once instead.
        let mut found = Vec::with_capacity(ids.len());
        for id in ids {
            found.extend(self.find(&id).await?);
        }
        Ok(found)
    }

    async fn save(&self, tag: &Tag) -> Result<(), RepoError> {
        self.save_rows(&to_rows(tag)).await
    }

    async fn delete(&self, id: &TagId) -> Result<bool, RepoError> {
        // The parts' rows go with it (ON DELETE CASCADE).
        // spellbook:allow user-scoped-sql — Tag is shared: every person reads it
        let statement = r#"
            DELETE FROM "tags"
            WHERE "tag_key" = ?"#;
        let done = sqlx::query(statement)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(refused_delete)?;
        Ok(done.rows_affected() == 1)
    }
}

/// Adds the root's row, or writes it over the stored one with the same id.
async fn write_tags_row(connection: &mut SqliteConnection, row: &TagRow) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "tags" ("tag_key", "name")
        VALUES (?, ?)
        ON CONFLICT ("tag_key") DO UPDATE SET
            "tag_key" = excluded."tag_key", "name" = excluded."name""#;
    sqlx::query(statement)
        .bind(row.tag_key)
        .bind(&row.name)
        .execute(connection)
        .await?;
    Ok(())
}

/// The ids of every tags, newest first (an id grows with time).
async fn read_tags_ids(pool: &SqlitePool) -> Result<Vec<TagId>, RepoError> {
    // spellbook:allow user-scoped-sql — Tag is shared: every person reads it
    let statement = r#"
        SELECT "tag_key" FROM "tags"
        ORDER BY "tag_key" DESC"#;
    Ok(sqlx::query_scalar::<_, TagId>(statement)
        .fetch_all(pool)
        .await?)
}

/// The root's row with this id.
async fn read_tags_row(
    connection: &mut SqliteConnection,
    id: &TagId,
) -> Result<Option<TagRow>, RepoError> {
    // spellbook:allow user-scoped-sql — Tag is shared: every person reads it
    let statement = r#"
        SELECT "tag_key", "name"
        FROM "tags"
        WHERE "tag_key" = ?"#;
    Ok(sqlx::query_as::<_, TagRow>(statement)
        .bind(id)
        .fetch_optional(connection)
        .await?)
}

/// One tag, made by `full_sample` and not saved: each root it points at is stored
/// first, through that root's own `stored_sample`.
#[cfg(test)]
pub async fn unsaved_sample(
    _pool: &SqlitePool,
    _owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Tag, RepoError> {
    Ok(full_sample())
}

/// One tag stored, with everything it points at: the row other
/// tests start from (`unsaved_sample`, saved).
#[cfg(test)]
pub async fn stored_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<Tag, RepoError> {
    let tag = unsaved_sample(pool, owner).await?;
    SqliteTagRepo::new(pool.clone()).save(&tag).await?;
    Ok(tag)
}

/// Stores a row of another table that names this tag and does not go with it (no `ON
/// DELETE CASCADE`), so deleting the tag is refused: what a test of a refused delete
/// needs. It names the table and key column as they were approved (`tags`).
#[cfg(test)]
pub async fn a_row_naming(pool: &SqlitePool, id: &TagId) -> Result<(), RepoError> {
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS "rows_naming_tags" ("named" TEXT NOT NULL REFERENCES "tags" ("tag_key"))"#,
    )
    .execute(pool)
    .await?;
    sqlx::query(r#"INSERT INTO "rows_naming_tags" ("named") VALUES (?)"#)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
#[path = "sqlite_tag_repo_test.rs"]
mod tests;
