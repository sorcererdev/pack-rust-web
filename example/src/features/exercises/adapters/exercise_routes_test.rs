use super::*;
use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::adapters::sqlite_exercise_repo::stored_sample;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::aggregate_pages::testing;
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

/// The handlers reach data only through the service (rule 4): the file names no repository.
#[test]
fn the_routes_call_no_repository() {
    let routes = include_str!("exercise_routes.rs");
    assert!(!routes.contains("_repo."), "a handler calls a repository");
}

#[tokio::test]
async fn the_list_shows_every_exercise() {
    let (app, person) = signed_in().await;
    let own = stored_sample(&app.pool, &person).await.unwrap();

    let response = app.get("/exercises").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response.body.contains(&format!("/exercises/{}", own.id)),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn its_page_shows_it() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();

    let response = app.get(&format!("/exercises/{}", stored.id)).await;

    assert_eq!(response.status, 200, "{}", response.body);
}

/// A missing exercise is `404` on every route that names one.
#[tokio::test]
async fn a_missing_one_is_404() {
    let (app, person) = signed_in().await;
    let ids = [ExerciseId::new()];
    let update_form = an_update_form(&app, &person).await;

    for id in ids {
        let here = format!("/exercises/{id}");
        assert_eq!(app.get(&here).await.status, 404, "GET {here}");
        assert_eq!(
            app.htmx_form("DELETE", &here, &[] as &[(&str, &str)])
                .await
                .status,
            404,
            "DELETE {here}"
        );
        assert_eq!(
            app.get(&format!("{here}/edit")).await.status,
            404,
            "GET {here}/edit"
        );
        assert_eq!(
            app.htmx_form("PUT", &here, &update_form).await.status,
            404,
            "PUT {here}"
        );
    }
}

/// A write sent from another site's page is refused before any handler runs.
#[tokio::test]
async fn a_write_from_another_site_is_403() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/exercises/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );

    assert_eq!(
        testing::from_another_site(&app, "POST", "/exercises").await,
        403
    );
    assert_eq!(testing::from_another_site(&app, "PUT", &here).await, 403);
    assert_eq!(testing::from_another_site(&app, "DELETE", &here).await, 403);
}

#[tokio::test]
async fn the_new_page_is_a_plain_form() {
    let (app, _) = signed_in().await;

    let response = app.get("/exercises/new").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains("<form method=\"post\" action=\"/exercises\">"),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn adding_goes_to_the_new_ones_page() {
    let (app, person) = signed_in().await;
    let form = a_create_form(&app, &person).await;

    let response = app.post_form("/exercises", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    let to = response.header("location").unwrap_or_default();
    assert!(to.starts_with("/exercises/"), "{to}");
    assert_eq!(app.get(to).await.status, 200);
}

/// A create form whose `name` does not read comes back with its message, `422`.
#[tokio::test]
async fn create_with_a_bad_name_is_422() {
    let (app, person) = signed_in().await;
    let bad = " ";
    let form = testing::with_field(a_create_form(&app, &person).await, "name", bad);

    let response = app.post_form("/exercises", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A create form whose `added_on` does not read comes back with its message, `422`.
#[tokio::test]
async fn create_with_a_bad_added_on_is_422() {
    let (app, person) = signed_in().await;
    let bad = "27/11/2026";
    let form = testing::with_field(a_create_form(&app, &person).await, "added_on", bad);

    let response = app.post_form("/exercises", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A new page form every rule accepts: each reference a row of the person's.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_create_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![
        ("name", "Sample".to_string()),
        ("added_on", "2026-11-27".to_string()),
    ]
}

#[tokio::test]
async fn the_edit_page_sends_a_put() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();

    let response = app.get(&format!("/exercises/{}/edit", stored.id)).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains(&format!("hx-put=\"/exercises/{}\"", stored.id)),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn saving_answers_hx_redirect_to_its_page() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    let here = format!("/exercises/{}", stored.id);
    let form = an_update_form(&app, &person).await;

    let response = app.htmx_form("PUT", &here, &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some(here.as_str()));
    let saved =
        crate::features::exercises::adapters::sqlite_exercise_repo::SqliteExerciseRepo::new(
            app.pool.clone(),
        )
        .find(&stored.id)
        .await
        .unwrap()
        .unwrap();
    let shown = UpdateExerciseForm::from(&saved);
    assert_eq!(shown.name, sent(&form, "name"), "name was not saved");
    assert_eq!(
        shown.added_on,
        sent(&form, "added_on"),
        "added_on was not saved"
    );
}

/// The value `form` sends for the field `name`.
fn sent(form: &[(&'static str, String)], name: &str) -> String {
    form.iter()
        .find(|(field, _)| *field == name)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

/// A update form whose `name` does not read comes back with its message, `422`.
#[tokio::test]
async fn update_with_a_bad_name_is_422() {
    let (app, person) = signed_in().await;
    let bad = " ";
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    let form = testing::with_field(an_update_form(&app, &person).await, "name", bad);

    let response = app
        .htmx_form("PUT", &format!("/exercises/{}", stored.id), &form)
        .await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A update form whose `added_on` does not read comes back with its message, `422`.
#[tokio::test]
async fn update_with_a_bad_added_on_is_422() {
    let (app, person) = signed_in().await;
    let bad = "27/11/2026";
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    let form = testing::with_field(an_update_form(&app, &person).await, "added_on", bad);

    let response = app
        .htmx_form("PUT", &format!("/exercises/{}", stored.id), &form)
        .await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// An edit page form every rule accepts: each reference a row of the person's.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn an_update_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![
        ("name", "Sample".to_string()),
        ("added_on", "2026-11-27".to_string()),
    ]
}

#[tokio::test]
async fn deleting_answers_hx_redirect_to_the_list() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/exercises/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );

    let response = app.htmx_form("DELETE", &here, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some("/exercises"));
    assert_eq!(app.get(&here).await.status, 404);
}

/// One that other rows still point at stays, and its page says why, `409`.
#[tokio::test]
async fn deleting_one_in_use_is_409() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    crate::features::exercises::adapters::sqlite_exercise_repo::a_row_naming(&app.pool, &stored.id)
        .await
        .unwrap();
    let here = format!("/exercises/{}", stored.id);

    let response = app.htmx_form("DELETE", &here, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 409, "{}", response.body);
    assert_eq!(app.get(&here).await.status, 200);
}
