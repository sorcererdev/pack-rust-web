use crate::features::workouts::adapters::components::set_form::SetForm;
use crate::features::workouts::adapters::components::workout_form::WorkoutForm;
use crate::features::workouts::adapters::sqlite_set_repo;
use crate::features::workouts::adapters::sqlite_workout_repo;
use crate::features::workouts::ports::set_repo::SetRepo;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::features::workouts::usecases::list_sets;
use crate::features::workouts::usecases::list_workouts;
use crate::shared::test::TestApp;

/// axum refuses two handlers for the same method and path when the router is built, so building
/// it is the test.
#[tokio::test]
async fn its_routes_do_not_overlap() {
    let _routes = super::routes();
    let _app = TestApp::new().await;
}

/// `app` and a new workout form every rule accepts: the fields of a sample row, whose
/// references are stored first as the signed-in person's own rows. The sample row is removed
/// again, so its values are free for a new one.
async fn with_a_good_workout_form(app: TestApp) -> (TestApp, Vec<(&'static str, String)>) {
    let template = sqlite_workout_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    sqlite_workout_repo::SqliteWorkoutRepo::new(app.pool.clone())
        .delete(&app.user_id(), template.id)
        .await
        .unwrap();
    let form = WorkoutForm::from(&template).pairs();
    (app, form)
}

/// The person's workouts, newest first, as stored.
async fn stored_workouts(
    app: &TestApp,
) -> Vec<crate::features::workouts::domain::workout::Workout> {
    sqlite_workout_repo::SqliteWorkoutRepo::new(app.pool.clone())
        .list(&app.user_id(), 1000, 0)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_workouts_page_shows_the_persons_workouts() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_workout_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get("/workouts").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let row = format!(r#"id="workout-{}""#, stored.id);
    assert!(response.body.contains(&row), "{}", response.body);
}

#[tokio::test]
async fn the_nav_of_a_signed_in_person_links_to_the_workouts_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;

    let response = app.get("/").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let link = r#"<a href="/workouts">Workouts</a>"#;
    assert!(response.body.contains(link), "{}", response.body);
}

#[tokio::test]
async fn sending_the_workout_form_by_htmx_answers_a_blank_form_and_the_new_row() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_workout_form(app).await;

    let response = app.htmx_form("POST", "/workouts", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let stored = stored_workouts(&app).await;
    assert_eq!(stored.len(), 1);
    let row = format!(r#"id="workout-{}""#, stored[0].id);
    assert!(
        response.body.contains(r#"id="workout-new""#),
        "{}",
        response.body
    );
    assert!(response.body.contains(&row), "{}", response.body);
    assert!(!response.body.contains("<html"), "a component, not a page");
}

#[tokio::test]
async fn sending_the_workout_form_without_htmx_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_workout_form(app).await;

    let response = app.post_form("/workouts", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/workouts"));
    assert_eq!(stored_workouts(&app).await.len(), 1);
}

/// A form hosted on another page of the site carries that page's path in `return_to`.
#[tokio::test]
async fn the_workout_form_sent_from_another_page_goes_back_there() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_workout_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.post_form("/workouts", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/elsewhere/7"));
}

/// Over htmx, the next blank form a hosted form gets still knows where it lives.
#[tokio::test]
async fn the_workout_form_sent_from_another_page_by_htmx_keeps_its_return_to() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_workout_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.htmx_form("POST", "/workouts", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let kept = r#"name="return_to" value="/elsewhere/7""#;
    assert!(response.body.contains(kept), "{}", response.body);
}

/// `return_to` never sends a person to another site: the form goes back to the list.
#[tokio::test]
async fn the_workout_form_returning_to_another_site_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_workout_form(app).await;
    let form = [form, vec![("return_to", "//evil.example".to_string())]].concat();

    let response = app.post_form("/workouts", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/workouts"));
}

#[tokio::test]
async fn the_workout_form_with_a_bad_performed_on_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_workout_form(app).await;
    let form = crate::shared::test::with_field(form, "performed_on", "27/11/2026");

    let response = app.htmx_form("POST", "/workouts", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Enter a date like 2026-11-27"),
        "{}",
        response.body
    );
    assert!(
        response.body.contains(r#"id="workout-new""#),
        "the form, again"
    );
    assert!(stored_workouts(&app).await.is_empty());
}

#[tokio::test]
async fn the_workout_form_with_a_bad_started_at_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_workout_form(app).await;
    let form = crate::shared::test::with_field(form, "started_at", "x");

    let response = app.htmx_form("POST", "/workouts", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Enter a date and time"),
        "{}",
        response.body
    );
    assert!(
        response.body.contains(r#"id="workout-new""#),
        "the form, again"
    );
    assert!(stored_workouts(&app).await.is_empty());
}

#[tokio::test]
async fn another_persons_workout_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_workout_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ana_id = ana.user_id();
    let (ben, form) = with_a_good_workout_form(ana.signed_up_as("ben@example.test").await).await;
    let path = format!("/workouts/{}", theirs.id);

    assert_eq!(ben.htmx_get(&format!("{path}/edit")).await.status, 404);
    assert_eq!(ben.htmx_form("PUT", &path, &form).await.status, 404);
    assert_eq!(ben.request("DELETE", &path).await.status, 404);
    let repo = sqlite_workout_repo::SqliteWorkoutRepo::new(ben.pool.clone());
    assert_eq!(repo.get(&ana_id, theirs.id).await.unwrap(), Some(theirs));
}

#[tokio::test]
async fn editing_workout_rows_in_place_saves_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_workout_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_workout_form(app).await;
    let path = format!("/workouts/{}", stored.id);

    let edit = app.htmx_get(&format!("{path}/edit")).await;
    assert_eq!(edit.status, 200, "{}", edit.body);
    assert!(
        edit.body.contains(&format!(r#"hx-put="{path}""#)),
        "{}",
        edit.body
    );

    let saved = app.htmx_form("PUT", &path, &form).await;
    assert_eq!(saved.status, 200, "{}", saved.body);
    let row = format!(r#"id="workout-{}""#, stored.id);
    assert!(saved.body.contains(&row), "{}", saved.body);
    let changed = stored_workouts(&app).await;
    assert_eq!(WorkoutForm::from(&changed[0]).pairs(), form);
}

#[tokio::test]
async fn deleting_workout_rows_removes_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_workout_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app
        .request("DELETE", &format!("/workouts/{}", stored.id))
        .await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(stored_workouts(&app).await.is_empty());
}

#[tokio::test]
async fn page_2_of_workouts_shows_the_rows_after_the_first_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    for _ in 0..=list_workouts::PAGE_SIZE {
        sqlite_workout_repo::sample(&app.pool, &app.user_id())
            .await
            .unwrap();
    }
    let stored = stored_workouts(&app).await;
    let newest = format!(r#"id="workout-{}""#, stored[0].id);
    let oldest = format!(r#"id="workout-{}""#, stored[stored.len() - 1].id);

    let first = app.get("/workouts").await.body;
    let second = app.get("/workouts?page=2").await.body;

    assert!(
        first.contains(&newest) && !first.contains(&oldest),
        "{first}"
    );
    assert!(
        second.contains(&oldest) && !second.contains(&newest),
        "{second}"
    );
}

#[tokio::test]
async fn show_workout_answers() {
    let app = TestApp::new()
        .await
        .signed_up_as("someone@example.test")
        .await;
    let workout = sqlite_workout_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get(&format!("/workouts/{}", workout.id)).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(response.body.contains("2026-11-27"), "{}", response.body);
}

/// The workout page hosts the add-set form: it posts to `/sets`, comes back to the page, and has
/// the workout chosen.
#[tokio::test]
async fn the_workout_page_adds_a_set_to_its_workout() {
    let app = TestApp::new()
        .await
        .signed_up_as("someone@example.test")
        .await;
    let workout = sqlite_workout_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let here = format!("/workouts/{}", workout.id);

    let response = app.get(&here).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let returns = format!(r#"name="return_to" value="{here}""#);
    let chosen = format!(r#"value="{}" selected"#, workout.id);
    assert!(
        response.body.contains(r#"hx-post="/sets""#),
        "{}",
        response.body
    );
    assert!(response.body.contains(&returns), "{}", response.body);
    assert!(response.body.contains(&chosen), "{}", response.body);
}

#[tokio::test]
async fn another_persons_workout_page_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_workout_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ben = ana.signed_up_as("ben@example.test").await;

    let response = ben.get(&format!("/workouts/{}", theirs.id)).await;

    assert_eq!(response.status, 404);
}

/// `app` and a new set form every rule accepts: the fields of a sample row, whose
/// references are stored first as the signed-in person's own rows. The sample row is removed
/// again, so its values are free for a new one.
async fn with_a_good_set_form(app: TestApp) -> (TestApp, Vec<(&'static str, String)>) {
    let template = sqlite_set_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    sqlite_set_repo::SqliteSetRepo::new(app.pool.clone())
        .delete(&app.user_id(), template.id)
        .await
        .unwrap();
    let form = SetForm::from(&template).pairs();
    (app, form)
}

/// The person's sets, newest first, as stored.
async fn stored_sets(app: &TestApp) -> Vec<crate::features::workouts::domain::set::Set> {
    sqlite_set_repo::SqliteSetRepo::new(app.pool.clone())
        .list(&app.user_id(), 1000, 0)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_sets_page_shows_the_persons_sets() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_set_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get("/sets").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let row = format!(r#"id="set-{}""#, stored.id);
    assert!(response.body.contains(&row), "{}", response.body);
}

#[tokio::test]
async fn the_nav_of_a_signed_in_person_links_to_the_sets_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;

    let response = app.get("/").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let link = r#"<a href="/sets">Sets</a>"#;
    assert!(response.body.contains(link), "{}", response.body);
}

#[tokio::test]
async fn sending_the_set_form_by_htmx_answers_a_blank_form_and_the_new_row() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;

    let response = app.htmx_form("POST", "/sets", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let stored = stored_sets(&app).await;
    assert_eq!(stored.len(), 1);
    let row = format!(r#"id="set-{}""#, stored[0].id);
    assert!(
        response.body.contains(r#"id="set-new""#),
        "{}",
        response.body
    );
    assert!(response.body.contains(&row), "{}", response.body);
    assert!(!response.body.contains("<html"), "a component, not a page");
}

#[tokio::test]
async fn sending_the_set_form_without_htmx_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;

    let response = app.post_form("/sets", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/sets"));
    assert_eq!(stored_sets(&app).await.len(), 1);
}

/// A form hosted on another page of the site carries that page's path in `return_to`.
#[tokio::test]
async fn the_set_form_sent_from_another_page_goes_back_there() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.post_form("/sets", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/elsewhere/7"));
}

/// Over htmx, the next blank form a hosted form gets still knows where it lives.
#[tokio::test]
async fn the_set_form_sent_from_another_page_by_htmx_keeps_its_return_to() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.htmx_form("POST", "/sets", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let kept = r#"name="return_to" value="/elsewhere/7""#;
    assert!(response.body.contains(kept), "{}", response.body);
}

/// `return_to` never sends a person to another site: the form goes back to the list.
#[tokio::test]
async fn the_set_form_returning_to_another_site_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;
    let form = [form, vec![("return_to", "//evil.example".to_string())]].concat();

    let response = app.post_form("/sets", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/sets"));
}

#[tokio::test]
async fn the_set_form_with_a_bad_workout_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;
    let form = crate::shared::test::with_field(form, "workout_id", "x");

    let response = app.htmx_form("POST", "/sets", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(response.body.contains("Choose one"), "{}", response.body);
    assert!(response.body.contains(r#"id="set-new""#), "the form, again");
    assert!(stored_sets(&app).await.is_empty());
}

#[tokio::test]
async fn the_set_form_with_a_bad_exercise_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;
    let form = crate::shared::test::with_field(form, "exercise_id", "x");

    let response = app.htmx_form("POST", "/sets", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(response.body.contains("Choose one"), "{}", response.body);
    assert!(response.body.contains(r#"id="set-new""#), "the form, again");
    assert!(stored_sets(&app).await.is_empty());
}

#[tokio::test]
async fn the_set_form_with_a_bad_reps_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;
    let form = crate::shared::test::with_field(form, "reps", "x");

    let response = app.htmx_form("POST", "/sets", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Enter a whole number"),
        "{}",
        response.body
    );
    assert!(response.body.contains(r#"id="set-new""#), "the form, again");
    assert!(stored_sets(&app).await.is_empty());
}

#[tokio::test]
async fn the_set_form_with_a_bad_weight_kg_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;
    let form = crate::shared::test::with_field(form, "weight_kg", "x");

    let response = app.htmx_form("POST", "/sets", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Enter a number"),
        "{}",
        response.body
    );
    assert!(response.body.contains(r#"id="set-new""#), "the form, again");
    assert!(stored_sets(&app).await.is_empty());
}

#[tokio::test]
async fn the_set_form_with_a_bad_rpe_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_set_form(app).await;
    let form = crate::shared::test::with_field(form, "rpe", "x");

    let response = app.htmx_form("POST", "/sets", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Enter a number"),
        "{}",
        response.body
    );
    assert!(response.body.contains(r#"id="set-new""#), "the form, again");
    assert!(stored_sets(&app).await.is_empty());
}

#[tokio::test]
async fn the_set_form_naming_another_persons_workout_is_refused() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs =
        crate::features::workouts::adapters::sqlite_workout_repo::sample(&ana.pool, &ana.user_id())
            .await
            .unwrap();
    let (ben, form) = with_a_good_set_form(ana.signed_up_as("ben@example.test").await).await;
    let form = crate::shared::test::with_field(form, "workout_id", &theirs.id.to_string());

    let response = ben.htmx_form("POST", "/sets", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Choose one of yours"),
        "{}",
        response.body
    );
    assert!(stored_sets(&ben).await.is_empty());
}

#[tokio::test]
async fn the_set_form_naming_another_persons_exercise_is_refused() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = crate::features::exercises::adapters::sqlite_exercise_repo::sample(
        &ana.pool,
        &ana.user_id(),
    )
    .await
    .unwrap();
    let (ben, form) = with_a_good_set_form(ana.signed_up_as("ben@example.test").await).await;
    let form = crate::shared::test::with_field(form, "exercise_id", &theirs.id.to_string());

    let response = ben.htmx_form("POST", "/sets", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Choose one of yours"),
        "{}",
        response.body
    );
    assert!(stored_sets(&ben).await.is_empty());
}

#[tokio::test]
async fn another_persons_set_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_set_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ana_id = ana.user_id();
    let (ben, form) = with_a_good_set_form(ana.signed_up_as("ben@example.test").await).await;
    let path = format!("/sets/{}", theirs.id);

    assert_eq!(ben.htmx_get(&format!("{path}/edit")).await.status, 404);
    assert_eq!(ben.htmx_form("PUT", &path, &form).await.status, 404);
    assert_eq!(ben.request("DELETE", &path).await.status, 404);
    let repo = sqlite_set_repo::SqliteSetRepo::new(ben.pool.clone());
    assert_eq!(repo.get(&ana_id, theirs.id).await.unwrap(), Some(theirs));
}

#[tokio::test]
async fn editing_set_rows_in_place_saves_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_set_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_set_form(app).await;
    let path = format!("/sets/{}", stored.id);

    let edit = app.htmx_get(&format!("{path}/edit")).await;
    assert_eq!(edit.status, 200, "{}", edit.body);
    assert!(
        edit.body.contains(&format!(r#"hx-put="{path}""#)),
        "{}",
        edit.body
    );

    let saved = app.htmx_form("PUT", &path, &form).await;
    assert_eq!(saved.status, 200, "{}", saved.body);
    let row = format!(r#"id="set-{}""#, stored.id);
    assert!(saved.body.contains(&row), "{}", saved.body);
    let changed = stored_sets(&app).await;
    assert_eq!(SetForm::from(&changed[0]).pairs(), form);
}

#[tokio::test]
async fn deleting_set_rows_removes_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_set_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.request("DELETE", &format!("/sets/{}", stored.id)).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(stored_sets(&app).await.is_empty());
}

#[tokio::test]
async fn page_2_of_sets_shows_the_rows_after_the_first_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    for _ in 0..=list_sets::PAGE_SIZE {
        sqlite_set_repo::sample(&app.pool, &app.user_id())
            .await
            .unwrap();
    }
    let stored = stored_sets(&app).await;
    let newest = format!(r#"id="set-{}""#, stored[0].id);
    let oldest = format!(r#"id="set-{}""#, stored[stored.len() - 1].id);

    let first = app.get("/sets").await.body;
    let second = app.get("/sets?page=2").await.body;

    assert!(
        first.contains(&newest) && !first.contains(&oldest),
        "{first}"
    );
    assert!(
        second.contains(&oldest) && !second.contains(&newest),
        "{second}"
    );
}
