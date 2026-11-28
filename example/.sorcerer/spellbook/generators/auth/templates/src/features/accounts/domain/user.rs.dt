//! A user: the person behind an account.

use time::OffsetDateTime;

use super::email::Email;
use super::password::PasswordHash;

crate::id_newtype!(UserId);

/// An account. Every record a person owns carries their `UserId`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub password_hash: PasswordHash,
    pub created_at: OffsetDateTime,
}

impl User {
    /// A new account with a fresh id, made at `now`.
    pub fn new(email: Email, password_hash: PasswordHash, now: OffsetDateTime) -> User {
        User {
            id: UserId::new(),
            email,
            password_hash,
            created_at: now,
        }
    }
}

#[cfg(test)]
#[path = "user_test.rs"]
mod tests;
