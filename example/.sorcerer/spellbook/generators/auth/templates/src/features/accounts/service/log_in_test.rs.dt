use super::*;
use crate::features::accounts::adapters::sqlite_user_repo::SqliteUserRepo;
use crate::shared::db;
use crate::shared::test::{self, PASSWORD};

fn input(email: &str, password: &str) -> LogInInput {
    LogInInput {
        email: email.to_string(),
        password: password.to_string(),
    }
}

#[tokio::test]
async fn the_right_password_logs_in() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let users = SqliteUserRepo::new(pool);

    let logged_in = log_in(&users, input(user.email.as_str(), PASSWORD))
        .await
        .unwrap();

    assert_eq!(logged_in.id, user.id);
}

#[tokio::test]
async fn a_wrong_password_and_an_unknown_email_look_the_same() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let users = SqliteUserRepo::new(pool);

    let wrong_password = log_in(&users, input(user.email.as_str(), "not the password")).await;
    let unknown_email = log_in(&users, input("nobody@example.test", PASSWORD)).await;

    assert!(matches!(wrong_password, Err(LogInError::BadCredentials)));
    assert!(matches!(unknown_email, Err(LogInError::BadCredentials)));
}
