//! Logging in: an email and the password it signed up with.

use crate::features::accounts::domain::email::Email;
use crate::features::accounts::domain::password;
use crate::features::accounts::domain::user::User;
use crate::features::accounts::ports::user_repo::UserRepo;
use crate::shared::repo::RepoError;

/// What the log-in form sends.
pub struct LogInInput {
    pub email: String,
    pub password: String,
}

#[derive(Debug, thiserror::Error)]
pub enum LogInError {
    /// The email has no account or the password is wrong; which one is never said.
    #[error("that email and password do not match an account")]
    BadCredentials,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// The user whose email and password these are. An unknown email takes as long as a wrong
/// password, so the answer's timing does not tell which emails have accounts.
///
/// Example: the right password is `Ok(user)`; a wrong one, or an email with no account, is
/// `Err(BadCredentials)`.
// spellbook:allow service-takes-user — logging in is how a person becomes the user
pub async fn log_in(users: &dyn UserRepo, input: LogInInput) -> Result<User, LogInError> {
    let user = match Email::parse(&input.email) {
        Ok(email) => users.find_by_email(&email).await?,
        Err(_) => None,
    };
    match user {
        Some(user) if password::verify(&input.password, &user.password_hash) => Ok(user),
        Some(_) => Err(LogInError::BadCredentials),
        None => {
            password::verify_against_nobody(&input.password);
            Err(LogInError::BadCredentials)
        }
    }
}

#[cfg(test)]
#[path = "log_in_test.rs"]
mod tests;
