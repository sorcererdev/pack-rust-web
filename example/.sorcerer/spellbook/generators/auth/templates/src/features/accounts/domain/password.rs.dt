//! Passwords: how long one must be, and hashing with Argon2id (the PHC string is what is stored).
//! Pure computation: no I/O, only the CPU.

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash as Phc;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};

use crate::shared::form::FieldErrors;

/// The shortest password accepted. Length is what makes a password hard to guess.
pub const SHORTEST: usize = 10;

/// The longest password accepted, so a megabyte of text cannot keep the CPU busy.
pub const LONGEST: usize = 256;

/// A password's Argon2id hash as a PHC string (`$argon2id$v=19$m=19456,t=2,p=1$…`), salted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordHash(String);

impl PasswordHash {
    /// A hash read back from storage.
    pub fn from_stored(phc: String) -> PasswordHash {
        PasswordHash(phc)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Hashing failed: the system's random source could not give a salt.
#[derive(Debug, thiserror::Error)]
#[error("the password could not be hashed: {0}")]
pub struct HashingFailed(String);

/// A password long enough and not too long; else an error on the `password` field.
///
/// Example: `acceptable("short")` is an error saying it needs 10 characters.
pub fn acceptable(plain: &str) -> Result<(), FieldErrors> {
    let length = plain.chars().count();
    if length < SHORTEST {
        Err(FieldErrors::default().with("password", format!("Use at least {SHORTEST} characters")))
    } else if length > LONGEST {
        Err(FieldErrors::default().with("password", format!("Use at most {LONGEST} characters")))
    } else {
        Ok(())
    }
}

/// The password's hash with a fresh random salt and Argon2id's default cost.
pub fn hash(plain: &str) -> Result<PasswordHash, HashingFailed> {
    Argon2::default()
        .hash_password(plain.as_bytes())
        .map(|phc| PasswordHash(phc.to_string()))
        .map_err(|error| HashingFailed(error.to_string()))
}

/// Whether `plain` is the password `hash` was made from.
pub fn verify(plain: &str, hash: &PasswordHash) -> bool {
    Phc::new(hash.as_str()).is_ok_and(|phc| {
        Argon2::default()
            .verify_password(plain.as_bytes(), &phc)
            .is_ok()
    })
}

/// Spends the time a real check takes, for an email with no account, so the time a log-in
/// takes does not tell anyone which emails have accounts.
pub fn verify_against_nobody(plain: &str) {
    let _ = verify(plain, &PasswordHash(NOBODY.to_string()));
}

/// The hash of a password nobody has, made with the same cost as `hash`.
const NOBODY: &str = "$argon2id$v=19$m=19456,t=2,p=1$L8hXMcENy7f+qQ4vy/X2iQ$m+sIk7OOYBxOEx13m5+MoUyop4yAgZb+qtZh5iT1RP8";

#[cfg(test)]
#[path = "password_test.rs"]
mod tests;
