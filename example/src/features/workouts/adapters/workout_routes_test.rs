use super::*;
use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::adapters::sqlite_workout_repo::stored_sample;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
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

/// The handlers reach data only through the use cases (rule 4): the file names no repository.
#[test]
fn the_routes_call_no_repository() {
    let routes = include_str!("workout_routes.rs");
    assert!(!routes.contains("_repo."), "a handler calls a repository");
}

#[tokio::test]
async fn the_list_shows_the_persons_own_only() {
    let (app, person) = signed_in().await;
    let own = stored_sample(&app.pool, &person).await.unwrap();
    let theirs = stored_sample(&app.pool, &a_stranger(&app).await)
        .await
        .unwrap();

    let response = app.get("/workouts").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response.body.contains(&format!("/workouts/{}", own.id)),
        "{}",
        response.body
    );
    assert!(
        !response.body.contains(&theirs.id.to_string()),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn its_page_shows_it_and_its_forms() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();

    let response = app.get(&format!("/workouts/{}", stored.id)).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains(&format!("action=\"/workouts/{}/add_entry\"", stored.id)),
        "no add_entry form: {}",
        response.body
    );
    assert!(
        response
            .body
            .contains(&format!("action=\"/workouts/{}/log_set\"", stored.id)),
        "no log_set form: {}",
        response.body
    );
    assert!(
        response
            .body
            .contains(&format!("action=\"/workouts/{}/remove_set\"", stored.id)),
        "no remove_set form: {}",
        response.body
    );
    assert!(
        response
            .body
            .contains(&format!("action=\"/workouts/{}/move_up\"", stored.id)),
        "no move_up form: {}",
        response.body
    );
    assert!(
        response
            .body
            .contains(&format!("action=\"/workouts/{}/swap_entries\"", stored.id)),
        "no swap_entries form: {}",
        response.body
    );
}

/// Another person's workout, or a missing one, is `404` on every route that names one.
#[tokio::test]
async fn another_persons_or_a_missing_one_is_404() {
    let (app, person) = signed_in().await;
    let theirs = stored_sample(&app.pool, &a_stranger(&app).await)
        .await
        .unwrap();
    let ids = [theirs.id, WorkoutId::new()];
    let update_form = an_update_form(&app, &person).await;
    let add_entry_form = a_add_entry_form(&app, &person).await;
    let log_set_form = a_log_set_form(&app, &person).await;
    let remove_set_form = a_remove_set_form(&app, &person).await;
    let move_up_form = a_move_up_form(&app, &person).await;
    let swap_entries_form = a_swap_entries_form(&app, &person).await;

    for id in ids {
        let here = format!("/workouts/{id}");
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
        let to = format!("{here}/add_entry");
        assert_eq!(
            app.post_form(&to, &add_entry_form).await.status,
            404,
            "POST {to}"
        );
        let to = format!("{here}/log_set");
        assert_eq!(
            app.post_form(&to, &log_set_form).await.status,
            404,
            "POST {to}"
        );
        let to = format!("{here}/remove_set");
        assert_eq!(
            app.post_form(&to, &remove_set_form).await.status,
            404,
            "POST {to}"
        );
        let to = format!("{here}/move_up");
        assert_eq!(
            app.post_form(&to, &move_up_form).await.status,
            404,
            "POST {to}"
        );
        let to = format!("{here}/swap_entries");
        assert_eq!(
            app.post_form(&to, &swap_entries_form).await.status,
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
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );

    assert_eq!(
        testing::from_another_site(&app, "POST", "/workouts").await,
        403
    );
    assert_eq!(testing::from_another_site(&app, "PUT", &here).await, 403);
    assert_eq!(testing::from_another_site(&app, "DELETE", &here).await, 403);
    assert_eq!(
        testing::from_another_site(&app, "POST", &format!("{here}/add_entry")).await,
        403
    );
    assert_eq!(
        testing::from_another_site(&app, "POST", &format!("{here}/log_set")).await,
        403
    );
    assert_eq!(
        testing::from_another_site(&app, "POST", &format!("{here}/remove_set")).await,
        403
    );
    assert_eq!(
        testing::from_another_site(&app, "POST", &format!("{here}/move_up")).await,
        403
    );
    assert_eq!(
        testing::from_another_site(&app, "POST", &format!("{here}/swap_entries")).await,
        403
    );
}

#[tokio::test]
async fn the_new_page_is_a_plain_form() {
    let (app, _) = signed_in().await;

    let response = app.get("/workouts/new").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains("<form method=\"post\" action=\"/workouts\">"),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn adding_goes_to_the_new_ones_page() {
    let (app, person) = signed_in().await;
    let form = a_create_form(&app, &person).await;

    let response = app.post_form("/workouts", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    let to = response.header("location").unwrap_or_default();
    assert!(to.starts_with("/workouts/"), "{to}");
    assert_eq!(app.get(to).await.status, 200);
}

/// A create form whose `performed_on` does not read comes back with its message, `422`.
#[tokio::test]
async fn create_with_a_bad_performed_on_is_422() {
    let (app, person) = signed_in().await;
    let bad = "27/11/2026";
    let form = testing::with_field(a_create_form(&app, &person).await, "performed_on", bad);

    let response = app.post_form("/workouts", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A new page form every rule accepts: each reference a row of the person's.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_create_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![("performed_on", "2026-11-27".to_string())]
}

#[tokio::test]
async fn the_edit_page_sends_a_put() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();

    let response = app.get(&format!("/workouts/{}/edit", stored.id)).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains(&format!("hx-put=\"/workouts/{}\"", stored.id)),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn saving_answers_hx_redirect_to_its_page() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    let here = format!("/workouts/{}", stored.id);
    let form = an_update_form(&app, &person).await;

    let response = app.htmx_form("PUT", &here, &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some(here.as_str()));
    let saved = crate::features::workouts::adapters::sqlite_workout_repo::SqliteWorkoutRepo::new(
        app.pool.clone(),
    )
    .find(&person, &stored.id)
    .await
    .unwrap()
    .unwrap();
    let shown = UpdateWorkoutForm::from(&saved);
    assert_eq!(
        shown.performed_on,
        sent(&form, "performed_on"),
        "performed_on was not saved"
    );
}

/// The value `form` sends for the field `name`.
fn sent(form: &[(&'static str, String)], name: &str) -> String {
    form.iter()
        .find(|(field, _)| *field == name)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

/// A update form whose `performed_on` does not read comes back with its message, `422`.
#[tokio::test]
async fn update_with_a_bad_performed_on_is_422() {
    let (app, person) = signed_in().await;
    let bad = "27/11/2026";
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    let form = testing::with_field(an_update_form(&app, &person).await, "performed_on", bad);

    let response = app
        .htmx_form("PUT", &format!("/workouts/{}", stored.id), &form)
        .await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// An edit page form every rule accepts: each reference a row of the person's.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn an_update_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![("performed_on", "2026-11-27".to_string())]
}

#[tokio::test]
async fn deleting_answers_hx_redirect_to_the_list() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );

    let response = app.htmx_form("DELETE", &here, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some("/workouts"));
    assert_eq!(app.get(&here).await.status, 404);
}

/// One that other rows still point at stays, and its page says why, `409`.
#[tokio::test]
async fn deleting_one_in_use_is_409() {
    let (app, person) = signed_in().await;
    let stored = stored_sample(&app.pool, &person).await.unwrap();
    crate::features::workouts::adapters::sqlite_workout_repo::a_row_naming(&app.pool, &stored.id)
        .await
        .unwrap();
    let here = format!("/workouts/{}", stored.id);

    let response = app.htmx_form("DELETE", &here, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 409, "{}", response.body);
    assert_eq!(app.get(&here).await.status, 200);
}

/// The add_entry form goes back to the page (`303`), or, when the workout refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn add_entry_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = a_add_entry_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/add_entry"), &form).await;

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

/// A add_entry form whose `exercise` does not read comes back with its message, `422`.
#[tokio::test]
async fn add_entry_with_a_bad_exercise_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = testing::with_field(a_add_entry_form(&app, &person).await, "exercise", bad);

    let response = app.post_form(&format!("{here}/add_entry"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A add_entry form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_add_entry_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![(
        "exercise",
        crate::features::exercises::adapters::sqlite_exercise_repo::stored_sample(
            &app.pool, person,
        )
        .await
        .unwrap()
        .id
        .to_string(),
    )]
}

/// The log_set form goes back to the page (`303`), or, when the workout refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn log_set_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = a_log_set_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/log_set"), &form).await;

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

/// A log_set form whose `entry` does not read comes back with its message, `422`.
#[tokio::test]
async fn log_set_with_a_bad_entry_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = testing::with_field(a_log_set_form(&app, &person).await, "entry", bad);

    let response = app.post_form(&format!("{here}/log_set"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A log_set form whose `reps` does not read comes back with its message, `422`.
#[tokio::test]
async fn log_set_with_a_bad_reps_is_422() {
    let (app, person) = signed_in().await;
    let bad = "x";
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = testing::with_field(a_log_set_form(&app, &person).await, "reps", bad);

    let response = app.post_form(&format!("{here}/log_set"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A log_set form whose `weight` does not read comes back with its message, `422`.
#[tokio::test]
async fn log_set_with_a_bad_weight_is_422() {
    let (app, person) = signed_in().await;
    let bad = "x";
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = testing::with_field(a_log_set_form(&app, &person).await, "weight", bad);

    let response = app.post_form(&format!("{here}/log_set"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A log_set form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_log_set_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![
        ("entry", EntryId::new().to_string()),
        ("reps", "5".to_string()),
        ("weight", "82.5".to_string()),
    ]
}

/// The remove_set form goes back to the page (`303`), or, when the workout refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn remove_set_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = a_remove_set_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/remove_set"), &form).await;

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

/// A remove_set form whose `entry` does not read comes back with its message, `422`.
#[tokio::test]
async fn remove_set_with_a_bad_entry_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = testing::with_field(a_remove_set_form(&app, &person).await, "entry", bad);

    let response = app.post_form(&format!("{here}/remove_set"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A remove_set form whose `set` does not read comes back with its message, `422`.
#[tokio::test]
async fn remove_set_with_a_bad_set_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = testing::with_field(a_remove_set_form(&app, &person).await, "set", bad);

    let response = app.post_form(&format!("{here}/remove_set"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A remove_set form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_remove_set_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![
        ("entry", EntryId::new().to_string()),
        ("set", SetId::new().to_string()),
    ]
}

/// The move_up form goes back to the page (`303`), or, when the workout refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn move_up_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = a_move_up_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/move_up"), &form).await;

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

/// A move_up form whose `entry` does not read comes back with its message, `422`.
#[tokio::test]
async fn move_up_with_a_bad_entry_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = testing::with_field(a_move_up_form(&app, &person).await, "entry", bad);

    let response = app.post_form(&format!("{here}/move_up"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A move_up form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_move_up_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![("entry", "0".to_string())]
}

/// The swap_entries form goes back to the page (`303`), or, when the workout refuses it, shows the
/// page again with the refusal by the form (`422`): the sample input does not know the
/// aggregate's parts, so either may be right; the use case's tests judge which.
#[tokio::test]
async fn swap_entries_goes_back_to_the_page_or_shows_its_refusal() {
    let (app, person) = signed_in().await;
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = a_swap_entries_form(&app, &person).await;

    let response = app.post_form(&format!("{here}/swap_entries"), &form).await;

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

/// A swap_entries form whose `first` does not read comes back with its message, `422`.
#[tokio::test]
async fn swap_entries_with_a_bad_first_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = testing::with_field(a_swap_entries_form(&app, &person).await, "first", bad);

    let response = app.post_form(&format!("{here}/swap_entries"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A swap_entries form whose `second` does not read comes back with its message, `422`.
#[tokio::test]
async fn swap_entries_with_a_bad_second_is_422() {
    let (app, person) = signed_in().await;
    let bad = "nonsense";
    let here = format!(
        "/workouts/{}",
        stored_sample(&app.pool, &person).await.unwrap().id
    );
    let form = testing::with_field(a_swap_entries_form(&app, &person).await, "second", bad);

    let response = app.post_form(&format!("{here}/swap_entries"), &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
}

/// A swap_entries form every rule accepts: each reference a row of the person's, each part a fresh id.
#[allow(
    unused_variables,
    reason = "a form that names no other root stores nothing"
)]
async fn a_swap_entries_form(app: &TestApp, person: &UserId) -> Vec<(&'static str, String)> {
    vec![("first", "0".to_string()), ("second", "0".to_string())]
}
