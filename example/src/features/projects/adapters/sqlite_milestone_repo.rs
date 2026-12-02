//! Milestones in SQLite: the `milestones` table, every statement scoped by
//! `user_id`.

use async_trait::async_trait;
use sqlx::{AssertSqlSafe, SqlitePool};
use time::Date;
use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::milestone::Milestone;
use crate::features::projects::domain::milestone::MilestoneId;
use crate::features::projects::domain::project::ProjectId;
use crate::features::projects::ports::milestone_repo::MilestoneRepo;
use crate::shared::repo::{RepoError, refused_delete};

pub struct SqliteMilestoneRepo {
    pool: SqlitePool,
}

impl SqliteMilestoneRepo {
    pub fn new(pool: SqlitePool) -> SqliteMilestoneRepo {
        SqliteMilestoneRepo { pool }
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
    -- columns
    created_at,
    updated_at"#;

/// A `milestones` row as stored.
#[derive(sqlx::FromRow)]
struct StoredMilestone {
    id: MilestoneId,
    user_id: UserId,
    project_id: ProjectId,
    title: String,
    due_on: Option<Date>,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl From<StoredMilestone> for Milestone {
    fn from(row: StoredMilestone) -> Milestone {
        Milestone {
            id: row.id,
            user_id: row.user_id,
            project_id: row.project_id,
            title: row.title,
            due_on: row.due_on,
            // fields
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl MilestoneRepo for SqliteMilestoneRepo {
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Milestone>, RepoError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM milestones WHERE user_id = ? ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
        );
        let rows = sqlx::query_as::<_, StoredMilestone>(AssertSqlSafe(sql))
            .bind(user)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(Milestone::from).collect())
    }

    async fn get(&self, user: &UserId, id: MilestoneId) -> Result<Option<Milestone>, RepoError> {
        let sql = format!("SELECT {COLUMNS} FROM milestones WHERE user_id = ? AND id = ?");
        let row = sqlx::query_as::<_, StoredMilestone>(AssertSqlSafe(sql))
            .bind(user)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(Milestone::from))
    }

    async fn insert(&self, user: &UserId, milestone: &Milestone) -> Result<(), RepoError> {
        sqlx::query(
            r#"INSERT INTO milestones (
                id,
                user_id,
                "project_id",
                "title",
                "due_on",
                -- insert columns
                created_at,
                updated_at
            ) VALUES (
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
        .bind(milestone.id)
        .bind(user)
        .bind(milestone.project_id)
        .bind(&milestone.title)
        .bind(milestone.due_on)
        // insert binds
        .bind(milestone.created_at)
        .bind(milestone.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn update(&self, user: &UserId, milestone: &Milestone) -> Result<bool, RepoError> {
        let done = sqlx::query(
            r#"UPDATE milestones SET
                "project_id" = ?,
                "title" = ?,
                "due_on" = ?,
                -- update columns
                updated_at = ?
            WHERE user_id = ? AND id = ?"#,
        )
        .bind(milestone.project_id)
        .bind(&milestone.title)
        .bind(milestone.due_on)
        // update binds
        .bind(milestone.updated_at)
        .bind(user)
        .bind(milestone.id)
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn delete(&self, user: &UserId, id: MilestoneId) -> Result<bool, RepoError> {
        let done = sqlx::query("DELETE FROM milestones WHERE user_id = ? AND id = ?")
            .bind(user)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(refused_delete)?;
        Ok(done.rows_affected() == 1)
    }
}

/// One milestone of `user`'s, stored, with the values of `sample_input` (its references
/// are stored first, each through its own repository's `sample`): the row the tests start from.
#[cfg(test)]
pub async fn sample(pool: &SqlitePool, user: &UserId) -> Result<Milestone, RepoError> {
    let now = crate::shared::clock::FixedClock::default().0;
    let input = crate::features::projects::domain::milestone::sample_input();
    let milestone = Milestone {
        id: MilestoneId::new(),
        user_id: *user,
        project_id: crate::features::projects::adapters::sqlite_project_repo::sample(pool, user)
            .await?
            .id,
        title: input.title,
        due_on: input.due_on,
        // sample fields
        created_at: now,
        updated_at: now,
    };
    SqliteMilestoneRepo::new(pool.clone())
        .insert(user, &milestone)
        .await?;
    Ok(milestone)
}

#[cfg(test)]
#[path = "sqlite_milestone_repo_test.rs"]
mod tests;
