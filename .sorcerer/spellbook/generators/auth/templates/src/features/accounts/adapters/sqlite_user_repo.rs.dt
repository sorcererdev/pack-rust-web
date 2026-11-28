//! Users in SQLite, in the `users` table.

use async_trait::async_trait;
use sqlx::SqlitePool;
use time::OffsetDateTime;

use crate::features::accounts::domain::email::Email;
use crate::features::accounts::domain::password::PasswordHash;
use crate::features::accounts::domain::user::{User, UserId};
use crate::features::accounts::ports::user_repo::UserRepo;
use crate::shared::repo::RepoError;

pub struct SqliteUserRepo {
    pool: SqlitePool,
}

impl SqliteUserRepo {
    pub fn new(pool: SqlitePool) -> SqliteUserRepo {
        SqliteUserRepo { pool }
    }
}

/// A `users` row as stored.
#[derive(sqlx::FromRow)]
struct UserRow {
    id: UserId,
    email: String,
    password_hash: String,
    created_at: OffsetDateTime,
}

impl UserRow {
    fn into_user(self) -> Result<User, RepoError> {
        let email = Email::parse(&self.email).map_err(|_| {
            RepoError::Corrupt(format!("user {} has the email {:?}", self.id, self.email))
        })?;
        Ok(User {
            id: self.id,
            email,
            password_hash: PasswordHash::from_stored(self.password_hash),
            created_at: self.created_at,
        })
    }
}

#[async_trait]
impl UserRepo for SqliteUserRepo {
    async fn insert(&self, user: &User) -> Result<(), RepoError> {
        sqlx::query(
            "INSERT INTO users (id, email, password_hash, created_at) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(user.id)
        .bind(user.email.as_str())
        .bind(user.password_hash.as_str())
        .bind(user.created_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn find(&self, id: &UserId) -> Result<Option<User>, RepoError> {
        sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, created_at FROM users WHERE id = ?1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .map(UserRow::into_user)
        .transpose()
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepoError> {
        sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, created_at FROM users WHERE email = ?1",
        )
        .bind(email.as_str())
        .fetch_optional(&self.pool)
        .await?
        .map(UserRow::into_user)
        .transpose()
    }
}

#[cfg(test)]
#[path = "sqlite_user_repo_test.rs"]
mod tests;
