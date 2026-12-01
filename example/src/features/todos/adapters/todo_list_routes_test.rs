use super::*;
use crate::features::accounts::domain::user::UserId;
use crate::features::todos::adapters::sqlite_todo_list_repo::stored_sample;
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
    let routes = include_str!("todo_list_routes.rs");
    assert!(!routes.contains("_repo."), "a handler calls a repository");
}

#[tokio::test]
async fn the_list_shows_the_persons_own_only() {
    let (app, person) = signed_in().await;
    let own = stored_sample(&app.pool, &person).await.unwrap();
    let theirs = stored_sample(&app.pool, &a_stranger(&app).await)
        .await
        .unwrap();

    let response = app.get("/todo_lists").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response.body.contains(&format!("/todo_lists/{}", own.id())),
        "{}",
        response.body
    );
    assert!(
        !response.body.contains(&theirs.id().to_string()),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn its_page_shows_it_and_its_forms() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();

    let response = app.get(&format!("/todo_lists/{}", stored.id())).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains(&format!("action=\"/todo_lists/{}/add_item\"", stored.id())),
        "no add_item form: {}",
        response.body
    );
    assert!(
        response
            .body
            .contains(&format!("action=\"/todo_lists/{}/tick\"", stored.id())),
        "no tick form: {}",
        response.body
    );
}

/// Another person's todo list, or a missing one, is `404` on every route that names one.
#[tokio::test]
async fn another_persons_or_a_missing_one_is_404() {
    let (app, person) = signed_in().await;
    let theirs = stored_sample(&app.pool, &a_stranger(&app).await)
        .await
        .unwrap();
    let ids = [theirs.id(), TodoListId::new()];
    let add_item_form = a_add_item_form(&app, &person).await;
    let tick_form = a_tick_form(&app, &person).await;

    for id in ids {
        let here = format!("/todo_lists/{id}");
        assert_eq!(app.get(&here).await.status, 404, "GET {here}");
        assert_eq!(
            app.htmx_form("DELETE", &here, &[] as &[(&str, &str)])
                .await
                .status,
            404,
            "DELETE {here}"
        );
        let to = format!("{here}/add_item");
        assert_eq!(
            app.post_form(&to, &add_item_form).await.status,
            404,
            "POST {to}"
        );
        let to = format!("{here}/tick");
        assert_eq!(
            app.post_form(&to, &tick_form).await.status,
            404,
            "POST {to}"
        );
    }
}

/// A write sent from another site's page is refused before any handler runs.
#[tokio::test]
async fn a_write_from_another_site_is_403() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/todo_lists/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let none: &[(&str, &str)] = &[];

    assert_eq!(
        app.form_from_another_site("POST", "/todo_lists", none)
            .await
            .status,
        403
    );
    assert_eq!(
        app.form_from_another_site("DELETE", &here, none)
            .await
            .status,
        403
    );
    assert_eq!(
        app.form_from_another_site("POST", &format!("{here}/add_item"), none)
            .await
            .status,
        403
    );
    assert_eq!(
        app.form_from_another_site("POST", &format!("{here}/tick"), none)
            .await
            .status,
        403
    );
}

#[tokio::test]
async fn the_new_page_is_a_plain_form() {
    let (app, _) = signed_in().await;

    let response = app.get("/todo_lists/new").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains("<form method=\"post\" action=\"/todo_lists\">"),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn adding_goes_to_the_new_ones_page() {
    let (app, person) = signed_in().await;
    let form = a_create_form(&app, &person).await;

    let response = app.post_form("/todo_lists", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    let to = response.header("location").unwrap_or_default();
    assert!(to.starts_with("/todo_lists/"), "{to}");
    assert_eq!(app.get(to).await.status, 200);
}

/// A create form whose `title` does not read comes back with its message, `422`.
#[tokio::test]
async fn create_with_a_bad_title_is_422() {
    let (app, person) = signed_in().await;
    let bad = " ";
    let form = test::with_field(a_create_form(&app, &person).await, "title", bad);

    let response = app.post_form("/todo_lists", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A create form whose `due_on` does not read comes back with its message, `422`.
#[tokio::test]
async fn create_with_a_bad_due_on_is_422() {
    let (app, person) = signed_in().await;
    let bad = "27/11/2026";
    let form = test::with_field(a_create_form(&app, &person).await, "due_on", bad);

    let response = app.post_form("/todo_lists", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A create form whose `tag` does not read comes back with its message, `422`.
#[tokio::test]
async fn create_with_a_bad_tag_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let form = test::with_field(a_create_form(&app, &person).await, "tag", bad);

    let response = app.post_form("/todo_lists", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A new page form every rule accepts: each reference a row of the person's.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_create_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![
        ("title", "Sample".to_string()),
        ("due_on", "2026-11-27".to_string()),
        (
            "tag",
            crate::features::tags::adapters::sqlite_tag_repo::stored_sample(&app.pool, person)
                .await
                .unwrap()
                .id()
                .to_string(),
        ),
    ]
}

#[tokio::test]
async fn deleting_answers_hx_redirect_to_the_list() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/todo_lists/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );

    let response = app.htmx_form("DELETE", &here, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some("/todo_lists"));
    assert_eq!(app.get(&here).await.status, 404);
}

/// One that other rows still point at stays, and its page says why, `409`.
#[tokio::test]
async fn deleting_one_in_use_is_409() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    crate::features::todos::adapters::sqlite_todo_list_repo::a_row_naming(&app.pool, &stored.id())
        .await
        .unwrap();
    let here = format!("/todo_lists/{}", stored.id());

    let response = app.htmx_form("DELETE", &here, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 409, "{}", response.body);
    assert_eq!(app.get(&here).await.status, 200);
}

/// The add_item form goes back to the page (`303`), or, when the todo list refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn add_item_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/todo_lists/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = a_add_item_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/add_item"), &form).await;

    match response.status {
        303 => assert_eq!(response.header("location"), Some(here.as_str())),
        422 => assert!(
            response.body.contains("role=\"alert\""),
            "{}",
            response.body
        ),
        status => panic!("{status}: {}", response.body),
    }
}

/// A add_item form whose `text` does not read comes back with its message, `422`.
#[tokio::test]
async fn add_item_with_a_bad_text_is_422() {
    let (app, person) = signed_in().await;
    let bad = " ";
    let here = format!(
        "/todo_lists/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = test::with_field(a_add_item_form(&app, &person).await, "text", bad);

    let response = app.post_form(&format!("{here}/add_item"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A add_item form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_add_item_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![("text", "Sample".to_string())]
}

/// The tick form goes back to the page (`303`), or, when the todo list refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn tick_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/todo_lists/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = a_tick_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/tick"), &form).await;

    match response.status {
        303 => assert_eq!(response.header("location"), Some(here.as_str())),
        422 => assert!(
            response.body.contains("role=\"alert\""),
            "{}",
            response.body
        ),
        status => panic!("{status}: {}", response.body),
    }
}

/// A tick form whose `item` does not read comes back with its message, `422`.
#[tokio::test]
async fn tick_with_a_bad_item_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let here = format!(
        "/todo_lists/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = test::with_field(a_tick_form(&app, &person).await, "item", bad);

    let response = app.post_form(&format!("{here}/tick"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A tick form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_tick_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![("item", ItemId::new().to_string())]
}
