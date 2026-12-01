use super::*;
use crate::features::accounts::domain::user::UserId;
use crate::features::tags::adapters::sqlite_tag_repo::stored_sample;
use crate::shared::test::{self, TestApp};

/// The app signed up as a new person, and that person's id.
async fn signed_in() -> (TestApp, UserId) {
    let app = TestApp::new()
        .await
        .signed_up_as("person@example.test")
        .await;
    let person = app.user_id();
    (app, person)
}

/// A second person, saved straight to the database.
#[allow(
    dead_code,
    reason = "a shared root with no reference to one person's root asks for no stranger"
)]
async fn a_stranger(app: &TestApp) -> UserId {
    test::a_user_called(&app.pool, "stranger@example.test")
        .await
        .id
}

/// The handlers reach data only through the use cases (rule 4): the file names no repository.
#[test]
fn the_routes_call_no_repository() {
    let routes = include_str!("tag_routes.rs");
    assert!(!routes.contains("_repo."), "a handler calls a repository");
}

#[tokio::test]
async fn the_list_shows_every_tag() {
    let (app, person) = signed_in().await;
    let own = stored_sample(&app.pool, &person).await.unwrap();

    let response = app.get("/tags").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response.body.contains(&format!("/tags/{}", own.id())),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn its_page_shows_it() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();

    let response = app.get(&format!("/tags/{}", stored.id())).await;

    assert_eq!(response.status, 200, "{}", response.body);
}

/// A missing tag is `404` on every route that names one.
#[tokio::test]
async fn a_missing_one_is_404() {
    let (app, person) = signed_in().await;
    let ids = [TagId::new()];
    let _ = person;

    for id in ids {
        let here = format!("/tags/{id}");
        assert_eq!(app.get(&here).await.status, 404, "GET {here}");
    }
}

/// A read-only tag has no form: nothing adds, changes or deletes one.
#[tokio::test]
async fn it_cannot_be_changed() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/tags/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );

    assert_eq!(
        app.post_form("/tags", &[] as &[(&str, &str)]).await.status,
        405
    );
    assert_eq!(
        app.htmx_form("DELETE", &here, &[] as &[(&str, &str)])
            .await
            .status,
        405
    );
    assert_eq!(
        app.htmx_form("PUT", &here, &[] as &[(&str, &str)])
            .await
            .status,
        405
    );
    let page = app.get(&here).await.body;
    assert!(
        !page.contains("hx-delete") && !page.contains("/edit"),
        "{page}"
    );
}
