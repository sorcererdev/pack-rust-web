//! Signing up: a new account for an email nobody has used.

use crate::features::accounts::domain::email::Email;
use crate::features::accounts::domain::password;
use crate::features::accounts::domain::user::User;
use crate::features::accounts::ports::user_repo::UserRepo;
use crate::shared::clock::Clock;
use crate::shared::form::FieldErrors;
use crate::shared::repo::RepoError;

/// What the sign-up form sends.
pub struct SignUpInput {
    pub email: String,
    pub password: String,
}

#[derive(Debug, thiserror::Error)]
pub enum SignUpError {
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error("that email already has an account")]
    EmailTaken,
    #[error("the password could not be hashed: {0}")]
    Hashing(#[from] password::HashingFailed),
    #[error(transparent)]
    Repo(RepoError),
}

/// Makes the account: the email must parse and be free, the password long enough; the password
/// is stored only as its hash.
///
/// Example: signing up `ana@example.test` twice is `Ok(user)`, then `Err(EmailTaken)`.
// spellbook:allow service-takes-user — signing up comes before there is a user
pub async fn sign_up(
    users: &dyn UserRepo,
    clock: &dyn Clock,
    input: SignUpInput,
) -> Result<User, SignUpError> {
    let email = acceptable_input(&input).map_err(SignUpError::Invalid)?;
    if users
        .find_by_email(&email)
        .await
        .map_err(SignUpError::Repo)?
        .is_some()
    {
        return Err(SignUpError::EmailTaken);
    }
    let user = User::new(email, password::hash(&input.password)?, clock.now());
    match users.insert(&user).await {
        Ok(()) => Ok(user),
        Err(RepoError::Conflict(_)) => Err(SignUpError::EmailTaken),
        Err(error) => Err(SignUpError::Repo(error)),
    }
}

/// The parsed email, or every field's problem at once.
fn acceptable_input(input: &SignUpInput) -> Result<Email, FieldErrors> {
    match (
        Email::parse(&input.email),
        password::acceptable(&input.password),
    ) {
        (Ok(email), Ok(())) => Ok(email),
        (email, password) => Err(email
            .err()
            .unwrap_or_default()
            .merged(password.err().unwrap_or_default())),
    }
}

#[cfg(test)]
#[path = "sign_up_test.rs"]
mod tests;
