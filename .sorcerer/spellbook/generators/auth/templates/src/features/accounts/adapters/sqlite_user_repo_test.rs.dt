use super::*;
use crate::shared::clock::FixedClock;
use crate::shared::db;

fn a_new_user(email: &str) -> User {
    let email = Email::parse(email).unwrap();
    User::new(
        email,
        PasswordHash::from_stored("$argon2id$stored".to_string()),
        FixedClock::default().0,
    )
}

#[tokio::test]
async fn a_user_reads_back_by_id_and_by_email() {
    let users = SqliteUserRepo::new(db::in_memory().await);
    let user = a_new_user("ana@example.test");

    users.insert(&user).await.unwrap();

    assert_eq!(users.find(&user.id).await.unwrap(), Some(user.clone()));
    assert_eq!(users.find_by_email(&user.email).await.unwrap(), Some(user));
}

#[tokio::test]
async fn an_unknown_user_is_none() {
    let users = SqliteUserRepo::new(db::in_memory().await);

    assert_eq!(users.find(&UserId::new()).await.unwrap(), None);
}

#[tokio::test]
async fn a_second_user_with_the_same_email_is_a_conflict() {
    let users = SqliteUserRepo::new(db::in_memory().await);
    users.insert(&a_new_user("ana@example.test")).await.unwrap();

    let second = users.insert(&a_new_user("ana@example.test")).await;

    let Err(RepoError::Conflict(columns)) = second else {
        panic!("{second:?}");
    };
    assert_eq!(columns, ["email"]);
}
