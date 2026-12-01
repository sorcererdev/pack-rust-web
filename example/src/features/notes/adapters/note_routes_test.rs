use super::*;
use crate::features::accounts::domain::user::UserId;
use crate::features::notes::adapters::sqlite_note_repo::stored_sample;
use crate::features::notes::ports::note_repo::NoteRepo;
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
    let routes = include_str!("note_routes.rs");
    assert!(!routes.contains("_repo."), "a handler calls a repository");
}

#[tokio::test]
async fn the_list_shows_the_persons_own_only() {
    let (app, person) = signed_in().await;
    let own = stored_sample(&app.pool, &person).await.unwrap();
    let theirs = stored_sample(&app.pool, &a_stranger(&app).await)
        .await
        .unwrap();

    let response = app.get("/notes").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response.body.contains(&format!("/notes/{}", own.id())),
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

    let response = app.get(&format!("/notes/{}", stored.id())).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains(&format!("action=\"/notes/{}/clear\"", stored.id())),
        "no clear form: {}",
        response.body
    );
    assert!(
        response
            .body
            .contains(&format!("action=\"/notes/{}/tidy\"", stored.id())),
        "no tidy form: {}",
        response.body
    );
    assert!(
        response
            .body
            .contains(&format!("action=\"/notes/{}/relink\"", stored.id())),
        "no relink form: {}",
        response.body
    );
}

/// Another person's note, or a missing one, is `404` on every route that names one.
#[tokio::test]
async fn another_persons_or_a_missing_one_is_404() {
    let (app, person) = signed_in().await;
    let theirs = stored_sample(&app.pool, &a_stranger(&app).await)
        .await
        .unwrap();
    let ids = [theirs.id(), NoteId::new()];
    let update_form = an_update_form(&app, &person).await;
    let clear_form = a_clear_form(&app, &person).await;
    let tidy_form = a_tidy_form(&app, &person).await;
    let relink_form = a_relink_form(&app, &person).await;

    for id in ids {
        let here = format!("/notes/{id}");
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
        let to = format!("{here}/clear");
        assert_eq!(
            app.post_form(&to, &clear_form).await.status,
            404,
            "POST {to}"
        );
        let to = format!("{here}/tidy");
        assert_eq!(
            app.post_form(&to, &tidy_form).await.status,
            404,
            "POST {to}"
        );
        let to = format!("{here}/relink");
        assert_eq!(
            app.post_form(&to, &relink_form).await.status,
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
        "/notes/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let none: &[(&str, &str)] = &[];

    assert_eq!(
        app.form_from_another_site("POST", "/notes", none)
            .await
            .status,
        403
    );
    assert_eq!(
        app.form_from_another_site("PUT", &here, none).await.status,
        403
    );
    assert_eq!(
        app.form_from_another_site("DELETE", &here, none)
            .await
            .status,
        403
    );
    assert_eq!(
        app.form_from_another_site("POST", &format!("{here}/clear"), none)
            .await
            .status,
        403
    );
    assert_eq!(
        app.form_from_another_site("POST", &format!("{here}/tidy"), none)
            .await
            .status,
        403
    );
    assert_eq!(
        app.form_from_another_site("POST", &format!("{here}/relink"), none)
            .await
            .status,
        403
    );
}

#[tokio::test]
async fn the_new_page_is_a_plain_form() {
    let (app, _) = signed_in().await;

    let response = app.get("/notes/new").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains("<form method=\"post\" action=\"/notes\">"),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn adding_goes_to_the_new_ones_page() {
    let (app, person) = signed_in().await;
    let form = a_create_form(&app, &person).await;

    let response = app.post_form("/notes", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    let to = response.header("location").unwrap_or_default();
    assert!(to.starts_with("/notes/"), "{to}");
    assert_eq!(app.get(to).await.status, 200);
}

/// A create form whose `text` does not read comes back with its message, `422`.
#[tokio::test]
async fn create_with_a_bad_text_is_422() {
    let (app, person) = signed_in().await;
    let bad = " ";
    let form = test::with_field(a_create_form(&app, &person).await, "text", bad);

    let response = app.post_form("/notes", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A create form whose `list` does not read comes back with its message, `422`.
#[tokio::test]
async fn create_with_a_bad_list_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let form = test::with_field(a_create_form(&app, &person).await, "list", bad);

    let response = app.post_form("/notes", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// Another person's todo list in the create form is refused like a missing one, `422`.
#[tokio::test]
async fn create_with_another_persons_list_is_422() {
    let (app, person) = signed_in().await;
    let stranger = a_stranger(&app).await;
    let theirs = crate::features::todos::adapters::sqlite_todo_list_repo::stored_sample(
        &app.pool, &stranger,
    )
    .await
    .unwrap();
    let form = test::with_field(
        a_create_form(&app, &person).await,
        "list",
        &theirs.id().to_string(),
    );

    let response = app.post_form("/notes", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains(crate::shared::form::NOT_YOURS),
        "{}",
        response.body
    );
}

/// A new page form every rule accepts: each reference a row of the person's.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_create_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![
        ("text", "Sample".to_string()),
        (
            "list",
            crate::features::todos::adapters::sqlite_todo_list_repo::stored_sample(
                &app.pool, person,
            )
            .await
            .unwrap()
            .id()
            .to_string(),
        ),
    ]
}

#[tokio::test]
async fn the_edit_page_sends_a_put() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();

    let response = app.get(&format!("/notes/{}/edit", stored.id())).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains(&format!("hx-put=\"/notes/{}\"", stored.id())),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn saving_answers_hx_redirect_to_its_page() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    let here = format!("/notes/{}", stored.id());
    let form = an_update_form(&app, &person).await;

    let response = app.htmx_form("PUT", &here, &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some(here.as_str()));
    let saved =
        crate::features::notes::adapters::sqlite_note_repo::SqliteNoteRepo::new(app.pool.clone())
            .find(&person, &stored.id())
            .await
            .unwrap()
            .unwrap();
    let shown = UpdateNoteForm::from(&saved);
    assert_eq!(shown.text, sent(&form, "text"), "text was not saved");
}

/// The value `form` sends for the field `name`.
fn sent(form: &[(&'static str, String)], name: &str) -> String {
    form.iter()
        .find(|(field, _)| *field == name)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

/// A update form whose `text` does not read comes back with its message, `422`.
#[tokio::test]
async fn update_with_a_bad_text_is_422() {
    let (app, person) = signed_in().await;
    let bad = " ";
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    let form = test::with_field(an_update_form(&app, &person).await, "text", bad);

    let response = app
        .htmx_form("PUT", &format!("/notes/{}", stored.id()), &form)
        .await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// An edit page form every rule accepts: each reference a row of the person's.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn an_update_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![("text", "Sample".to_string())]
}

#[tokio::test]
async fn deleting_answers_hx_redirect_to_the_list() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/notes/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );

    let response = app.htmx_form("DELETE", &here, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some("/notes"));
    assert_eq!(app.get(&here).await.status, 404);
}

/// One that other rows still point at stays, and its page says why, `409`.
#[tokio::test]
async fn deleting_one_in_use_is_409() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    crate::features::notes::adapters::sqlite_note_repo::a_row_naming(&app.pool, &stored.id())
        .await
        .unwrap();
    let here = format!("/notes/{}", stored.id());

    let response = app.htmx_form("DELETE", &here, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 409, "{}", response.body);
    assert_eq!(app.get(&here).await.status, 200);
}

/// The clear form goes back to the page (`303`), or, when the note refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn clear_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/notes/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = a_clear_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/clear"), &form).await;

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

/// A clear form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_clear_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![]
}

/// The tidy form goes back to the page (`303`), or, when the note refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn tidy_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/notes/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = a_tidy_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/tidy"), &form).await;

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

/// A tidy form whose `shout` does not read comes back with its message, `422`.
#[tokio::test]
async fn tidy_with_a_bad_shout_is_422() {
    let (app, person) = signed_in().await;
    let bad = "maybe";
    let here = format!(
        "/notes/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = test::with_field(a_tidy_form(&app, &person).await, "shout", bad);

    let response = app.post_form(&format!("{here}/tidy"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A tidy form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_tidy_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![
        ("shout", "on".to_string()),
        ("suffix", "Sample".to_string()),
    ]
}

/// The relink form goes back to the page (`303`), or, when the note refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn relink_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/notes/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = a_relink_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/relink"), &form).await;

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

/// A relink form whose `list` does not read comes back with its message, `422`.
#[tokio::test]
async fn relink_with_a_bad_list_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let here = format!(
        "/notes/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = test::with_field(a_relink_form(&app, &person).await, "list", bad);

    let response = app.post_form(&format!("{here}/relink"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// Another person's todo list in the relink form is refused like a missing one, `422`.
#[tokio::test]
async fn relink_with_another_persons_list_is_422() {
    let (app, person) = signed_in().await;
    let stranger = a_stranger(&app).await;
    let theirs = crate::features::todos::adapters::sqlite_todo_list_repo::stored_sample(
        &app.pool, &stranger,
    )
    .await
    .unwrap();
    let here = format!(
        "/notes/{}",
        stored_sample(&app.pool, &person).await.unwrap().id()
    );
    let form = test::with_field(
        a_relink_form(&app, &person).await,
        "list",
        &theirs.id().to_string(),
    );

    let response = app.post_form(&format!("{here}/relink"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains(crate::shared::form::NOT_YOURS),
        "{}",
        response.body
    );
}

/// A relink form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_relink_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![(
        "list",
        crate::features::todos::adapters::sqlite_todo_list_repo::stored_sample(&app.pool, person)
            .await
            .unwrap()
            .id()
            .to_string(),
    )]
}
