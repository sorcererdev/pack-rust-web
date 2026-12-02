//! Tasks in SQLite: the `tasks` table, every statement scoped by
//! `user_id`.

use async_trait::async_trait;
use sqlx::{AssertSqlSafe, SqlitePool};
use time::Date;
use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::project::ProjectId;
use crate::features::tasks::domain::task::Task;
use crate::features::tasks::domain::task::TaskId;
use crate::features::tasks::ports::task_repo::TaskRepo;
use crate::shared::repo::{RepoError, refused_delete};

pub struct SqliteTaskRepo {
    pool: SqlitePool,
}

impl SqliteTaskRepo {
    pub fn new(pool: SqlitePool) -> SqliteTaskRepo {
        SqliteTaskRepo { pool }
    }
}

/// The columns every SELECT reads. The fields' names are quoted, so a field may be named like
/// an SQL word (`group`, `order`). The SELECTs are built from it and other constants only, never
/// from what a person typed, which is why they may be `AssertSqlSafe`.
const COLUMNS: &str = r#"
    id,
    user_id,
    "project_id",
    "title",
    "due_on",
    "hours",
    "notes",
    "done",
    -- columns
    created_at,
    updated_at"#;

/// A `tasks` row as stored.
#[derive(sqlx::FromRow)]
struct StoredTask {
    id: TaskId,
    user_id: UserId,
    project_id: ProjectId,
    title: String,
    due_on: Date,
    hours: f64,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
    notes: Option<String>,
    done: bool,
}

impl From<StoredTask> for Task {
    fn from(row: StoredTask) -> Task {
        Task {
            id: row.id,
            user_id: row.user_id,
            project_id: row.project_id,
            title: row.title,
            due_on: row.due_on,
            hours: row.hours,
            notes: row.notes,
            done: row.done,
            // fields
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl TaskRepo for SqliteTaskRepo {
    async fn list(&self, user: &UserId, limit: u32, offset: u32) -> Result<Vec<Task>, RepoError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM tasks WHERE user_id = ? ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
        );
        let rows = sqlx::query_as::<_, StoredTask>(AssertSqlSafe(sql))
            .bind(user)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(Task::from).collect())
    }

    async fn get(&self, user: &UserId, id: TaskId) -> Result<Option<Task>, RepoError> {
        let sql = format!("SELECT {COLUMNS} FROM tasks WHERE user_id = ? AND id = ?");
        let row = sqlx::query_as::<_, StoredTask>(AssertSqlSafe(sql))
            .bind(user)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(Task::from))
    }

    async fn insert(&self, user: &UserId, task: &Task) -> Result<(), RepoError> {
        sqlx::query(
            r#"INSERT INTO tasks (
                id,
                user_id,
                "project_id",
                "title",
                "due_on",
                "hours",
                "notes",
                "done",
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
                ?,
                -- insert values
                ?,
                ?
            )"#,
        )
        .bind(task.id)
        .bind(user)
        .bind(task.project_id)
        .bind(&task.title)
        .bind(task.due_on)
        .bind(task.hours)
        .bind(&task.notes)
        .bind(task.done)
        // insert binds
        .bind(task.created_at)
        .bind(task.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn update(&self, user: &UserId, task: &Task) -> Result<bool, RepoError> {
        let done = sqlx::query(
            r#"UPDATE tasks SET
                "project_id" = ?,
                "title" = ?,
                "due_on" = ?,
                "hours" = ?,
                "notes" = ?,
                "done" = ?,
                -- update columns
                updated_at = ?
            WHERE user_id = ? AND id = ?"#,
        )
        .bind(task.project_id)
        .bind(&task.title)
        .bind(task.due_on)
        .bind(task.hours)
        .bind(&task.notes)
        .bind(task.done)
        // update binds
        .bind(task.updated_at)
        .bind(user)
        .bind(task.id)
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn delete(&self, user: &UserId, id: TaskId) -> Result<bool, RepoError> {
        let done = sqlx::query("DELETE FROM tasks WHERE user_id = ? AND id = ?")
            .bind(user)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(refused_delete)?;
        Ok(done.rows_affected() == 1)
    }
}

/// One task of `user`'s, stored, with the values of `sample_input` (its references
/// are stored first, each through its own repository's `sample`): the row the tests start from.
#[cfg(test)]
pub async fn sample(pool: &SqlitePool, user: &UserId) -> Result<Task, RepoError> {
    let now = crate::shared::clock::FixedClock::default().0;
    let input = crate::features::tasks::domain::task::sample_input();
    let task = Task {
        id: TaskId::new(),
        user_id: *user,
        project_id: crate::features::projects::adapters::sqlite_project_repo::sample(pool, user)
            .await?
            .id,
        title: input.title,
        due_on: input.due_on,
        hours: input.hours,
        notes: input.notes,
        done: input.done,
        // sample fields
        created_at: now,
        updated_at: now,
    };
    SqliteTaskRepo::new(pool.clone())
        .insert(user, &task)
        .await?;
    Ok(task)
}

#[cfg(test)]
#[path = "sqlite_task_repo_test.rs"]
mod tests;
