use crate::features::exercises::adapters::components::exercise_form::ExerciseForm;
use crate::features::exercises::adapters::sqlite_exercise_repo;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::features::exercises::usecases::list_exercises;
use crate::shared::test::TestApp;

/// axum refuses two handlers for the same method and path when the router is built, so building
/// it is the test.
#[tokio::test]
async fn its_routes_do_not_overlap() {
    let _routes = super::routes();
    let _app = TestApp::new().await;
}

/// `app` and a new exercise form every rule accepts: the fields of a sample row, whose
/// references are stored first as the signed-in person's own rows. The sample row is removed
/// again, so its values are free for a new one.
async fn with_a_good_exercise_form(app: TestApp) -> (TestApp, Vec<(&'static str, String)>) {
    let template = sqlite_exercise_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    sqlite_exercise_repo::SqliteExerciseRepo::new(app.pool.clone())
        .delete(&app.user_id(), template.id)
        .await
        .unwrap();
    let form = ExerciseForm::from(&template).pairs();
    (app, form)
}

/// The person's exercises, newest first, as stored.
async fn stored_exercises(
    app: &TestApp,
) -> Vec<crate::features::exercises::domain::exercise::Exercise> {
    sqlite_exercise_repo::SqliteExerciseRepo::new(app.pool.clone())
        .list(&app.user_id(), 1000, 0)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_exercises_page_shows_the_persons_exercises() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_exercise_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get("/exercises").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let row = format!(r#"id="exercise-{}""#, stored.id);
    assert!(response.body.contains(&row), "{}", response.body);
}

#[tokio::test]
async fn the_nav_of_a_signed_in_person_links_to_the_exercises_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;

    let response = app.get("/").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let link = r#"<a href="/exercises">Exercises</a>"#;
    assert!(response.body.contains(link), "{}", response.body);
}

#[tokio::test]
async fn sending_the_exercise_form_by_htmx_answers_a_blank_form_and_the_new_row() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_exercise_form(app).await;

    let response = app.htmx_form("POST", "/exercises", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let stored = stored_exercises(&app).await;
    assert_eq!(stored.len(), 1);
    let row = format!(r#"id="exercise-{}""#, stored[0].id);
    assert!(
        response.body.contains(r#"id="exercise-new""#),
        "{}",
        response.body
    );
    assert!(response.body.contains(&row), "{}", response.body);
    assert!(!response.body.contains("<html"), "a component, not a page");
}

#[tokio::test]
async fn sending_the_exercise_form_without_htmx_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_exercise_form(app).await;

    let response = app.post_form("/exercises", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/exercises"));
    assert_eq!(stored_exercises(&app).await.len(), 1);
}

/// A form hosted on another page of the site carries that page's path in `return_to`.
#[tokio::test]
async fn the_exercise_form_sent_from_another_page_goes_back_there() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_exercise_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.post_form("/exercises", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/elsewhere/7"));
}

/// Over htmx, the next blank form a hosted form gets still knows where it lives.
#[tokio::test]
async fn the_exercise_form_sent_from_another_page_by_htmx_keeps_its_return_to() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_exercise_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.htmx_form("POST", "/exercises", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let kept = r#"name="return_to" value="/elsewhere/7""#;
    assert!(response.body.contains(kept), "{}", response.body);
}

/// `return_to` never sends a person to another site: the form goes back to the list.
#[tokio::test]
async fn the_exercise_form_returning_to_another_site_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_exercise_form(app).await;
    let form = [form, vec![("return_to", "//evil.example".to_string())]].concat();

    let response = app.post_form("/exercises", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/exercises"));
}

#[tokio::test]
async fn the_exercise_form_with_a_bad_name_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_exercise_form(app).await;
    let form = crate::shared::test::with_field(form, "name", " ");

    let response = app.htmx_form("POST", "/exercises", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(response.body.contains("Fill this in"), "{}", response.body);
    assert!(
        response.body.contains(r#"id="exercise-new""#),
        "the form, again"
    );
    assert!(stored_exercises(&app).await.is_empty());
}

#[tokio::test]
async fn another_persons_exercise_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_exercise_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ana_id = ana.user_id();
    let (ben, form) = with_a_good_exercise_form(ana.signed_up_as("ben@example.test").await).await;
    let path = format!("/exercises/{}", theirs.id);

    assert_eq!(ben.htmx_get(&format!("{path}/edit")).await.status, 404);
    assert_eq!(ben.htmx_form("PUT", &path, &form).await.status, 404);
    assert_eq!(ben.request("DELETE", &path).await.status, 404);
    let repo = sqlite_exercise_repo::SqliteExerciseRepo::new(ben.pool.clone());
    assert_eq!(repo.get(&ana_id, theirs.id).await.unwrap(), Some(theirs));
}

#[tokio::test]
async fn editing_exercise_rows_in_place_saves_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_exercise_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_exercise_form(app).await;
    let path = format!("/exercises/{}", stored.id);

    let edit = app.htmx_get(&format!("{path}/edit")).await;
    assert_eq!(edit.status, 200, "{}", edit.body);
    assert!(
        edit.body.contains(&format!(r#"hx-put="{path}""#)),
        "{}",
        edit.body
    );

    let saved = app.htmx_form("PUT", &path, &form).await;
    assert_eq!(saved.status, 200, "{}", saved.body);
    let row = format!(r#"id="exercise-{}""#, stored.id);
    assert!(saved.body.contains(&row), "{}", saved.body);
    let changed = stored_exercises(&app).await;
    assert_eq!(ExerciseForm::from(&changed[0]).pairs(), form);
}

#[tokio::test]
async fn deleting_exercise_rows_removes_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_exercise_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app
        .request("DELETE", &format!("/exercises/{}", stored.id))
        .await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(stored_exercises(&app).await.is_empty());
}

#[tokio::test]
async fn page_2_of_exercises_shows_the_rows_after_the_first_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    for _ in 0..=list_exercises::PAGE_SIZE {
        sqlite_exercise_repo::sample(&app.pool, &app.user_id())
            .await
            .unwrap();
    }
    let stored = stored_exercises(&app).await;
    let newest = format!(r#"id="exercise-{}""#, stored[0].id);
    let oldest = format!(r#"id="exercise-{}""#, stored[stored.len() - 1].id);

    let first = app.get("/exercises").await.body;
    let second = app.get("/exercises?page=2").await.body;

    assert!(
        first.contains(&newest) && !first.contains(&oldest),
        "{first}"
    );
    assert!(
        second.contains(&oldest) && !second.contains(&newest),
        "{second}"
    );
}
