use super::*;
use crate::features::accounts::adapters::sqlite_user_repo::SqliteUserRepo;
use crate::shared::clock::FixedClock;
use crate::shared::db;

fn input(email: &str, password: &str) -> SignUpInput {
    SignUpInput {
        email: email.to_string(),
        password: password.to_string(),
    }
}

#[tokio::test]
async fn signing_up_makes_an_account() {
    let users = SqliteUserRepo::new(db::in_memory().await);

    let user = sign_up(
        &users,
        &FixedClock::default(),
        input("Ana@example.test", "correct horse battery"),
    )
    .await
    .unwrap();

    assert_eq!(user.email.as_str(), "ana@example.test");
    assert_eq!(users.find(&user.id).await.unwrap(), Some(user));
}

#[tokio::test]
async fn an_email_signs_up_once() {
    let users = SqliteUserRepo::new(db::in_memory().await);
    let clock = FixedClock::default();
    sign_up(
        &users,
        &clock,
        input("ana@example.test", "correct horse battery"),
    )
    .await
    .unwrap();

    let again = sign_up(
        &users,
        &clock,
        input("ANA@example.test", "another long password"),
    )
    .await;

    assert!(matches!(again, Err(SignUpError::EmailTaken)), "{again:?}");
}

#[tokio::test]
async fn every_bad_field_is_reported_at_once() {
    let users = SqliteUserRepo::new(db::in_memory().await);

    let result = sign_up(&users, &FixedClock::default(), input("ana", "short")).await;

    let Err(SignUpError::Invalid(errors)) = result else {
        panic!("{result:?}")
    };
    assert_eq!(errors.for_field("email").len(), 1);
    assert_eq!(errors.for_field("password").len(), 1);
}
