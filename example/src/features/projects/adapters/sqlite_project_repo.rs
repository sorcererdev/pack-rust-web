//! Projects in SQLite: the `projects` table, every statement scoped by
//! `user_id`.

use async_trait::async_trait;
use sqlx::{AssertSqlSafe, SqlitePool};
use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::project::Project;
use crate::features::projects::domain::project::ProjectId;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::shared::repo::{RepoError, refused_delete};

pub struct SqliteProjectRepo {
    pool: SqlitePool,
}

impl SqliteProjectRepo {
    pub fn new(pool: SqlitePool) -> SqliteProjectRepo {
        SqliteProjectRepo { pool }
    }
}

/// The columns every SELECT reads. The fields' names are quoted, so a field may be named like
/// an SQL word (`group`, `order`). The SELECTs are built from it and other constants only, never
/// from what a person typed, which is why they may be `AssertSqlSafe`.
const COLUMNS: &str = r#"
    id,
    user_id,
    "name",
    "notes",
    -- columns
    created_at,
    updated_at"#;

/// A `projects` row as stored.
#[derive(sqlx::FromRow)]
struct StoredProject {
    id: ProjectId,
    user_id: UserId,
    name: String,
    notes: Option<String>,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl From<StoredProject> for Project {
    fn from(row: StoredProject) -> Project {
        Project {
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            notes: row.notes,
            // fields
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl ProjectRepo for SqliteProjectRepo {
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Project>, RepoError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM projects WHERE user_id = ? ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
        );
        let rows = sqlx::query_as::<_, StoredProject>(AssertSqlSafe(sql))
            .bind(user)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(Project::from).collect())
    }

    async fn get(&self, user: &UserId, id: ProjectId) -> Result<Option<Project>, RepoError> {
        let sql = format!("SELECT {COLUMNS} FROM projects WHERE user_id = ? AND id = ?");
        let row = sqlx::query_as::<_, StoredProject>(AssertSqlSafe(sql))
            .bind(user)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(Project::from))
    }

    async fn insert(&self, user: &UserId, project: &Project) -> Result<(), RepoError> {
        sqlx::query(
            r#"INSERT INTO projects (
                id,
                user_id,
                "name",
                "notes",
                -- insert columns
                created_at,
                updated_at
            ) VALUES (
                ?,
                ?,
                ?,
                ?,
                -- insert values
                ?,
                ?
            )"#,
        )
        .bind(project.id)
        .bind(user)
        .bind(&project.name)
        .bind(&project.notes)
        // insert binds
        .bind(project.created_at)
        .bind(project.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn update(&self, user: &UserId, project: &Project) -> Result<bool, RepoError> {
        let done = sqlx::query(
            r#"UPDATE projects SET
                "name" = ?,
                "notes" = ?,
                -- update columns
                updated_at = ?
            WHERE user_id = ? AND id = ?"#,
        )
        .bind(&project.name)
        .bind(&project.notes)
        // update binds
        .bind(project.updated_at)
        .bind(user)
        .bind(project.id)
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn delete(&self, user: &UserId, id: ProjectId) -> Result<bool, RepoError> {
        let done = sqlx::query("DELETE FROM projects WHERE user_id = ? AND id = ?")
            .bind(user)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(refused_delete)?;
        Ok(done.rows_affected() == 1)
    }
}

/// One project of `user`'s, stored, with the values of `sample_input` (its references
/// are stored first, each through its own repository's `sample`): the row the tests start from.
#[cfg(test)]
pub async fn sample(pool: &SqlitePool, user: &UserId) -> Result<Project, RepoError> {
    let now = crate::shared::clock::FixedClock::default().0;
    let input = crate::features::projects::domain::project::sample_input();
    let project = Project {
        id: ProjectId::new(),
        user_id: *user,
        name: input.name,
        notes: input.notes,
        // sample fields
        created_at: now,
        updated_at: now,
    };
    SqliteProjectRepo::new(pool.clone())
        .insert(user, &project)
        .await?;
    Ok(project)
}

#[cfg(test)]
#[path = "sqlite_project_repo_test.rs"]
mod tests;
