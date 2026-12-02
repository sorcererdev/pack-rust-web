//! Todo lists in SQLite, a row per part: `todo_lists`, `items`, `estimates`, `item_labels`, `steps`.
//! A save writes the whole todo list in one transaction: its root's row, then its parts'
//! rows, replaced.
//! Every statement is scoped by the owner, a part's through its root's row.

use async_trait::async_trait;
use sqlx::{SqliteConnection, SqlitePool};

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::adapters::todo_list_rows::*;
use crate::features::todos::domain::todo_list::TodoList;
use crate::features::todos::domain::todo_list::TodoListId;
use crate::features::todos::ports::todo_list_repo::TodoListRepo;
use crate::shared::repo::{RepoError, refused_delete};

pub struct SqliteTodoListRepo {
    pool: SqlitePool,
}

impl SqliteTodoListRepo {
    pub fn new(pool: SqlitePool) -> SqliteTodoListRepo {
        SqliteTodoListRepo { pool }
    }

    /// Writes the rows of one todo list in one transaction: the root's row (added, or
    /// written over the stored one), its parts' rows removed, then each part's rows added, parents
    /// first and in order. When any statement fails nothing is kept, and the stored
    /// todo list stays as it was.
    async fn save_rows(&self, rows: &TodoListRows) -> Result<(), RepoError> {
        let mut transaction = self.pool.begin().await?;
        write_todo_lists_row(&mut transaction, &rows.todo_lists).await?;
        remove_items(&mut transaction, &rows.todo_lists).await?;
        add_items(&mut transaction, &rows.items).await?;
        add_estimates(&mut transaction, &rows.estimates).await?;
        add_item_labels(&mut transaction, &rows.item_labels).await?;
        add_steps(&mut transaction, &rows.steps).await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Reads the rows of one todo list, the root's and then each part's, in one transaction
    /// so a save in between cannot mix two versions. `None` when there is no such root, or it is
    /// another person's.
    async fn find_rows(
        &self,
        owner: &UserId,
        id: &TodoListId,
    ) -> Result<Option<TodoListRows>, RepoError> {
        let mut transaction = self.pool.begin().await?;
        let Some(todo_lists) = read_todo_lists_row(&mut transaction, owner, id).await? else {
            return Ok(None);
        };
        let items = read_items(&mut transaction, owner, id).await?;
        let estimates = read_estimates(&mut transaction, owner, id).await?;
        let item_labels = read_item_labels(&mut transaction, owner, id).await?;
        let steps = read_steps(&mut transaction, owner, id).await?;
        Ok(Some(TodoListRows {
            todo_lists,
            items,
            estimates,
            item_labels,
            steps,
        }))
    }
}

#[async_trait]
impl TodoListRepo for SqliteTodoListRepo {
    async fn find(&self, owner: &UserId, id: &TodoListId) -> Result<Option<TodoList>, RepoError> {
        self.find_rows(owner, id).await?.map(from_rows).transpose()
    }

    async fn list(&self, owner: &UserId) -> Result<Vec<TodoList>, RepoError> {
        let ids = read_todo_lists_ids(&self.pool, owner).await?;
        // One read per todo list: fine while a person's list is short; a page of them would
        // read each table once instead.
        let mut found = Vec::with_capacity(ids.len());
        for id in ids {
            found.extend(self.find(owner, &id).await?);
        }
        Ok(found)
    }

    async fn save(&self, todo_list: &TodoList) -> Result<(), RepoError> {
        self.save_rows(&to_rows(todo_list)).await
    }

    async fn delete(&self, owner: &UserId, id: &TodoListId) -> Result<bool, RepoError> {
        // The parts' rows go with it (ON DELETE CASCADE).
        let statement = r#"
            DELETE FROM "todo_lists"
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
async fn write_todo_lists_row(
    connection: &mut SqliteConnection,
    row: &TodoListRow,
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "todo_lists" ("id", "owner_id", "title", "due_on", "tag_id")
        VALUES (?, ?, ?, ?, ?)
        ON CONFLICT ("id") DO UPDATE SET
            "id" = excluded."id", "owner_id" = excluded."owner_id", "title" = excluded."title", "due_on" = excluded."due_on", "tag_id" = excluded."tag_id"
        WHERE "todo_lists"."owner_id" = excluded."owner_id""#;
    let done = sqlx::query(statement)
        .bind(row.id)
        .bind(row.owner_id)
        .bind(&row.title)
        .bind(row.due_on)
        .bind(row.tag_id)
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

/// Removes the root's `items` rows; the rows under them go with them (ON DELETE CASCADE).
async fn remove_items(
    connection: &mut SqliteConnection,
    root: &TodoListRow,
) -> Result<(), RepoError> {
    let statement = r#"
        DELETE FROM "items"
        WHERE "list_id" IN (
            SELECT "id" FROM "todo_lists" WHERE "id" = ? AND "owner_id" = ?
        )"#;
    sqlx::query(statement)
        .bind(root.id)
        .bind(root.owner_id)
        .execute(connection)
        .await?;
    Ok(())
}

/// Adds the `items` rows, in the order given.
async fn add_items(connection: &mut SqliteConnection, rows: &[ItemRow]) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "items" ("id", "list_id", "position", "text", "done", "blocker_kind", "blocker_until_day", "blocker_waiting_on_tag_id", "window_present", "window_note", "window_span_from", "window_span_until")
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#;
    for row in rows {
        sqlx::query(statement)
            .bind(row.id)
            .bind(row.list_id)
            .bind(row.position)
            .bind(&row.text)
            .bind(row.done)
            .bind(&row.blocker_kind)
            .bind(row.blocker_until_day)
            .bind(row.blocker_waiting_on_tag_id)
            .bind(row.window_present)
            .bind(&row.window_note)
            .bind(row.window_span_from)
            .bind(row.window_span_until)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Adds the `estimates` rows, in the order given.
async fn add_estimates(
    connection: &mut SqliteConnection,
    rows: &[EstimateRow],
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "estimates" ("id", "item_id", "amount", "unit", "category_id")
        VALUES (?, ?, ?, ?, ?)"#;
    for row in rows {
        sqlx::query(statement)
            .bind(row.id)
            .bind(row.item_id)
            .bind(row.amount)
            .bind(&row.unit)
            .bind(row.category_id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Adds the `item_labels` rows, in the order given.
async fn add_item_labels(
    connection: &mut SqliteConnection,
    rows: &[ItemLabelsRow],
) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "item_labels" ("id", "item_id", "position", "value")
        VALUES (?, ?, ?, ?)"#;
    for row in rows {
        sqlx::query(statement)
            .bind(row.id)
            .bind(row.item_id)
            .bind(row.position)
            .bind(&row.value)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Adds the `steps` rows, in the order given.
async fn add_steps(connection: &mut SqliteConnection, rows: &[StepRow]) -> Result<(), RepoError> {
    let statement = r#"
        INSERT INTO "steps" ("id", "item_id", "position", "text", "effort_amount", "effort_unit", "hold_present", "hold_reason_kind", "hold_reason_until_day", "hold_reason_waiting_on_tag_id", "remark_present", "remark_text", "remark_on")
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#;
    for row in rows {
        sqlx::query(statement)
            .bind(row.id)
            .bind(row.item_id)
            .bind(row.position)
            .bind(&row.text)
            .bind(row.effort_amount)
            .bind(&row.effort_unit)
            .bind(row.hold_present)
            .bind(&row.hold_reason_kind)
            .bind(row.hold_reason_until_day)
            .bind(row.hold_reason_waiting_on_tag_id)
            .bind(row.remark_present)
            .bind(&row.remark_text)
            .bind(row.remark_on)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// The ids of the owner's todo lists, newest first (an id grows with time).
async fn read_todo_lists_ids(
    pool: &SqlitePool,
    owner: &UserId,
) -> Result<Vec<TodoListId>, RepoError> {
    let statement = r#"
        SELECT "id" FROM "todo_lists" WHERE "owner_id" = ?
        ORDER BY "id" DESC"#;
    Ok(sqlx::query_scalar::<_, TodoListId>(statement)
        .bind(owner)
        .fetch_all(pool)
        .await?)
}

/// The root's row with this id, when it is the owner's.
async fn read_todo_lists_row(
    connection: &mut SqliteConnection,
    owner: &UserId,
    id: &TodoListId,
) -> Result<Option<TodoListRow>, RepoError> {
    let statement = r#"
        SELECT "id", "owner_id", "title", "due_on", "tag_id"
        FROM "todo_lists"
        WHERE "id" = ? AND "owner_id" = ?"#;
    Ok(sqlx::query_as::<_, TodoListRow>(statement)
        .bind(id)
        .bind(owner)
        .fetch_optional(connection)
        .await?)
}

/// The root's `items` rows, when the root is the owner's, reached from the root's row
/// through each parent's row, in list order: by position.
async fn read_items(
    connection: &mut SqliteConnection,
    owner: &UserId,
    id: &TodoListId,
) -> Result<Vec<ItemRow>, RepoError> {
    let statement = r#"
        SELECT "items"."id", "items"."list_id", "items"."position", "items"."text", "items"."done", "items"."blocker_kind", "items"."blocker_until_day", "items"."blocker_waiting_on_tag_id", "items"."window_present", "items"."window_note", "items"."window_span_from", "items"."window_span_until"
        FROM "todo_lists"
        JOIN "items" ON "items"."list_id" = "todo_lists"."id"
        WHERE "todo_lists"."id" = ? AND "todo_lists"."owner_id" = ?
        ORDER BY "items"."position""#;
    Ok(sqlx::query_as::<_, ItemRow>(statement)
        .bind(id)
        .bind(owner)
        .fetch_all(connection)
        .await?)
}

/// The root's `estimates` rows, when the root is the owner's, reached from the root's row
/// through each parent's row, in list order: by each parent's position.
async fn read_estimates(
    connection: &mut SqliteConnection,
    owner: &UserId,
    id: &TodoListId,
) -> Result<Vec<EstimateRow>, RepoError> {
    let statement = r#"
        SELECT "estimates"."id", "estimates"."item_id", "estimates"."amount", "estimates"."unit", "estimates"."category_id"
        FROM "todo_lists"
        JOIN "items" ON "items"."list_id" = "todo_lists"."id"
        JOIN "estimates" ON "estimates"."item_id" = "items"."id"
        WHERE "todo_lists"."id" = ? AND "todo_lists"."owner_id" = ?
        ORDER BY "items"."position", "estimates"."id""#;
    Ok(sqlx::query_as::<_, EstimateRow>(statement)
        .bind(id)
        .bind(owner)
        .fetch_all(connection)
        .await?)
}

/// The root's `item_labels` rows, when the root is the owner's, reached from the root's row
/// through each parent's row, in list order: by each parent's position, then their own.
async fn read_item_labels(
    connection: &mut SqliteConnection,
    owner: &UserId,
    id: &TodoListId,
) -> Result<Vec<ItemLabelsRow>, RepoError> {
    let statement = r#"
        SELECT "item_labels"."id", "item_labels"."item_id", "item_labels"."position", "item_labels"."value"
        FROM "todo_lists"
        JOIN "items" ON "items"."list_id" = "todo_lists"."id"
        JOIN "item_labels" ON "item_labels"."item_id" = "items"."id"
        WHERE "todo_lists"."id" = ? AND "todo_lists"."owner_id" = ?
        ORDER BY "items"."position", "item_labels"."position""#;
    Ok(sqlx::query_as::<_, ItemLabelsRow>(statement)
        .bind(id)
        .bind(owner)
        .fetch_all(connection)
        .await?)
}

/// The root's `steps` rows, when the root is the owner's, reached from the root's row
/// through each parent's row, in list order: by each parent's position, then their own.
async fn read_steps(
    connection: &mut SqliteConnection,
    owner: &UserId,
    id: &TodoListId,
) -> Result<Vec<StepRow>, RepoError> {
    let statement = r#"
        SELECT "steps"."id", "steps"."item_id", "steps"."position", "steps"."text", "steps"."effort_amount", "steps"."effort_unit", "steps"."hold_present", "steps"."hold_reason_kind", "steps"."hold_reason_until_day", "steps"."hold_reason_waiting_on_tag_id", "steps"."remark_present", "steps"."remark_text", "steps"."remark_on"
        FROM "todo_lists"
        JOIN "items" ON "items"."list_id" = "todo_lists"."id"
        JOIN "steps" ON "steps"."item_id" = "items"."id"
        WHERE "todo_lists"."id" = ? AND "todo_lists"."owner_id" = ?
        ORDER BY "items"."position", "steps"."position""#;
    Ok(sqlx::query_as::<_, StepRow>(statement)
        .bind(id)
        .bind(owner)
        .fetch_all(connection)
        .await?)
}

/// One todo list, made by `full_sample` and not saved: each root it points at is stored
/// first, through that root's own `stored_sample`, and it belongs to `owner`.
#[cfg(test)]
pub async fn unsaved_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<TodoList, RepoError> {
    Ok(full_sample(
        *owner,
        crate::features::tags::adapters::sqlite_tag_repo::stored_sample(pool, owner)
            .await?
            .id,
        crate::features::tags::adapters::sqlite_tag_repo::stored_sample(pool, owner)
            .await?
            .id,
        crate::features::tags::adapters::sqlite_tag_repo::stored_sample(pool, owner)
            .await?
            .id,
    ))
}

/// One todo list stored for `owner`, with everything it points at: the row other
/// tests start from (`unsaved_sample`, saved).
#[cfg(test)]
pub async fn stored_sample(
    pool: &SqlitePool,
    owner: &crate::features::accounts::domain::user::UserId,
) -> Result<TodoList, RepoError> {
    let todo_list = unsaved_sample(pool, owner).await?;
    SqliteTodoListRepo::new(pool.clone())
        .save(&todo_list)
        .await?;
    Ok(todo_list)
}

/// Stores a row of another table that names this todo list and does not go with it (no `ON
/// DELETE CASCADE`), so deleting the todo list is refused: what a test of a refused delete
/// needs. It names the table and key column as they were approved (`todo_lists`).
#[cfg(test)]
pub async fn a_row_naming(pool: &SqlitePool, id: &TodoListId) -> Result<(), RepoError> {
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS "rows_naming_todo_lists" ("named" TEXT NOT NULL REFERENCES "todo_lists" ("id"))"#,
    )
    .execute(pool)
    .await?;
    sqlx::query(r#"INSERT INTO "rows_naming_todo_lists" ("named") VALUES (?)"#)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
#[path = "sqlite_todo_list_repo_test.rs"]
mod tests;
