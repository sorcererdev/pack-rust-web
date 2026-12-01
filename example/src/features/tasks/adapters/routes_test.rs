use crate::features::tasks::adapters::components::task_form::TaskForm;
use crate::features::tasks::adapters::sqlite_task_repo;
use crate::features::tasks::ports::task_repo::TaskRepo;
use crate::features::tasks::usecases::list_tasks;
use crate::shared::test::TestApp;

/// axum refuses two handlers for the same method and path when the router is built, so building
/// it is the test.
#[tokio::test]
async fn its_routes_do_not_overlap() {
    let _routes = super::routes();
    let _app = TestApp::new().await;
}

/// `app` and a new task form every rule accepts: the fields of a sample row, whose
/// references are stored first as the signed-in person's own rows. The sample row is removed
/// again, so its values are free for a new one.
async fn with_a_good_task_form(app: TestApp) -> (TestApp, Vec<(&'static str, String)>) {
    let template = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    sqlite_task_repo::SqliteTaskRepo::new(app.pool.clone())
        .delete(&app.user_id(), template.id)
        .await
        .unwrap();
    let form = TaskForm::from(&template).pairs();
    (app, form)
}

/// The person's tasks, newest first, as stored.
async fn stored_tasks(app: &TestApp) -> Vec<crate::features::tasks::domain::task::Task> {
    sqlite_task_repo::SqliteTaskRepo::new(app.pool.clone())
        .list(&app.user_id(), 1000, 0)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_tasks_page_lists_the_persons_tasks_each_linking_to_its_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get("/tasks").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let row = format!(r#"id="task-{}""#, stored.id);
    let link = format!(r#"href="/tasks/{}""#, stored.id);
    assert!(response.body.contains(&row), "{}", response.body);
    assert!(response.body.contains(&link), "{}", response.body);
    assert!(
        response.body.contains(r#"href="/tasks/new""#),
        "{}",
        response.body
    );
    assert!(
        !response.body.contains(r#"action="/tasks""#),
        "no form in the list"
    );
    assert!(!response.body.contains(" hx-"), "{}", response.body);
}

#[tokio::test]
async fn the_nav_of_a_signed_in_person_links_to_the_tasks_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;

    let response = app.get("/").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let link = r#"<a href="/tasks">Tasks</a>"#;
    assert!(response.body.contains(link), "{}", response.body);
}

#[tokio::test]
async fn the_new_task_page_is_a_plain_form_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;

    let response = app.get("/tasks/new").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let form = r#"<form method="post" action="/tasks">"#;
    assert!(response.body.contains(form), "{}", response.body);
    assert!(
        response.body.contains(r#"href="/tasks">Cancel"#),
        "{}",
        response.body
    );
    assert!(!response.body.contains(" hx-"), "{}", response.body);
}

#[tokio::test]
async fn adding_a_task_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_task_form(app).await;

    let response = app.post_form("/tasks", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/tasks"));
    assert_eq!(stored_tasks(&app).await.len(), 1);
}

/// A form hosted on another page of the site carries that page's path in `return_to`.
#[tokio::test]
async fn the_task_form_sent_from_another_page_goes_back_there() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_task_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.post_form("/tasks", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/elsewhere/7"));
}

/// `return_to` never sends a person to another site: the form goes back to the list.
#[tokio::test]
async fn the_task_form_returning_to_another_site_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_task_form(app).await;
    let form = [form, vec![("return_to", "//evil.example".to_string())]].concat();

    let response = app.post_form("/tasks", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/tasks"));
}

/// A bad project brings back the new page, or the edit page, with its message, and
/// changes nothing.
#[tokio::test]
async fn the_task_form_with_a_bad_project_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_task_form(app).await;
    let form = crate::shared::test::with_field(form, "project_id", "x");
    let path = format!("/tasks/{}", stored.id);

    let added = app.post_form("/tasks", &form).await;
    let saved = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(added.status, 422, "{}", added.body);
    assert!(added.body.contains("Choose one"), "{}", added.body);
    assert!(
        added.body.contains(r#"action="/tasks""#),
        "the new page, again"
    );
    assert_eq!(saved.status, 422, "{}", saved.body);
    assert!(saved.body.contains("Choose one"), "{}", saved.body);
    assert!(
        saved.body.contains(&format!(r#"hx-put="{path}""#)),
        "the edit page, again"
    );
    assert_eq!(stored_tasks(&app).await, vec![stored]);
}

/// A bad title brings back the new page, or the edit page, with its message, and
/// changes nothing.
#[tokio::test]
async fn the_task_form_with_a_bad_title_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_task_form(app).await;
    let form = crate::shared::test::with_field(form, "title", " ");
    let path = format!("/tasks/{}", stored.id);

    let added = app.post_form("/tasks", &form).await;
    let saved = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(added.status, 422, "{}", added.body);
    assert!(added.body.contains("Fill this in"), "{}", added.body);
    assert!(
        added.body.contains(r#"action="/tasks""#),
        "the new page, again"
    );
    assert_eq!(saved.status, 422, "{}", saved.body);
    assert!(saved.body.contains("Fill this in"), "{}", saved.body);
    assert!(
        saved.body.contains(&format!(r#"hx-put="{path}""#)),
        "the edit page, again"
    );
    assert_eq!(stored_tasks(&app).await, vec![stored]);
}

/// A bad due on brings back the new page, or the edit page, with its message, and
/// changes nothing.
#[tokio::test]
async fn the_task_form_with_a_bad_due_on_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_task_form(app).await;
    let form = crate::shared::test::with_field(form, "due_on", "27/11/2026");
    let path = format!("/tasks/{}", stored.id);

    let added = app.post_form("/tasks", &form).await;
    let saved = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(added.status, 422, "{}", added.body);
    assert!(
        added.body.contains("Enter a date like 2026-11-27"),
        "{}",
        added.body
    );
    assert!(
        added.body.contains(r#"action="/tasks""#),
        "the new page, again"
    );
    assert_eq!(saved.status, 422, "{}", saved.body);
    assert!(
        saved.body.contains("Enter a date like 2026-11-27"),
        "{}",
        saved.body
    );
    assert!(
        saved.body.contains(&format!(r#"hx-put="{path}""#)),
        "the edit page, again"
    );
    assert_eq!(stored_tasks(&app).await, vec![stored]);
}

/// A bad hours brings back the new page, or the edit page, with its message, and
/// changes nothing.
#[tokio::test]
async fn the_task_form_with_a_bad_hours_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_task_form(app).await;
    let form = crate::shared::test::with_field(form, "hours", "x");
    let path = format!("/tasks/{}", stored.id);

    let added = app.post_form("/tasks", &form).await;
    let saved = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(added.status, 422, "{}", added.body);
    assert!(added.body.contains("Enter a number"), "{}", added.body);
    assert!(
        added.body.contains(r#"action="/tasks""#),
        "the new page, again"
    );
    assert_eq!(saved.status, 422, "{}", saved.body);
    assert!(saved.body.contains("Enter a number"), "{}", saved.body);
    assert!(
        saved.body.contains(&format!(r#"hx-put="{path}""#)),
        "the edit page, again"
    );
    assert_eq!(stored_tasks(&app).await, vec![stored]);
}

#[tokio::test]
async fn the_task_form_naming_another_persons_project_is_refused() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs =
        crate::features::projects::adapters::sqlite_project_repo::sample(&ana.pool, &ana.user_id())
            .await
            .unwrap();
    let (ben, form) = with_a_good_task_form(ana.signed_up_as("ben@example.test").await).await;
    let form = crate::shared::test::with_field(form, "project_id", &theirs.id.to_string());

    let response = ben.post_form("/tasks", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Choose one of yours"),
        "{}",
        response.body
    );
    assert!(stored_tasks(&ben).await.is_empty());
}

#[tokio::test]
async fn the_task_page_shows_it_with_its_edit_link_and_delete_form() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let path = format!("/tasks/{}", stored.id);

    let response = app.get(&path).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response.body.contains(&format!(r#"href="{path}/edit""#)),
        "{}",
        response.body
    );
    assert!(
        response.body.contains(&format!(r#"hx-delete="{path}""#)),
        "{}",
        response.body
    );
    assert!(
        response.body.contains(r#"href="/tasks""#),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn the_edit_task_page_is_the_form_filled_in() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let path = format!("/tasks/{}", stored.id);

    let response = app.get(&format!("{path}/edit")).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response.body.contains(&format!(r#"hx-put="{path}""#)),
        "{}",
        response.body
    );
    assert!(
        response.body.contains(&format!(r#"href="{path}">Cancel"#)),
        "{}",
        response.body
    );
}

/// htmx sends the edit form; the answer sends the browser to the task's page.
#[tokio::test]
async fn saving_a_task_goes_to_its_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_task_form(app).await;
    let path = format!("/tasks/{}", stored.id);

    let response = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some(path.as_str()));
    let changed = stored_tasks(&app).await;
    assert_eq!(TaskForm::from(&changed[0]).pairs(), form);
}

#[tokio::test]
async fn deleting_a_task_goes_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let path = format!("/tasks/{}", stored.id);

    let response = app.htmx_form("DELETE", &path, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some("/tasks"));
    assert!(stored_tasks(&app).await.is_empty());
}

/// A task other rows still name stays, and its page comes back with the reason.
#[tokio::test]
async fn deleting_a_task_in_use_shows_why_on_its_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    crate::shared::test::a_row_naming(&app.pool, "tasks", &stored.id.to_string()).await;
    let path = format!("/tasks/{}", stored.id);

    let response = app.htmx_form("DELETE", &path, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 409, "{}", response.body);
    assert!(
        response.body.contains("so it was not deleted"),
        "{}",
        response.body
    );
    assert!(
        response.body.contains(&format!(r#"hx-delete="{path}""#)),
        "its page"
    );
    assert_eq!(stored_tasks(&app).await, vec![stored]);
}

/// Another person's task, and one that is not there, are not found on every route
/// that takes an id, and stay as they are.
#[tokio::test]
async fn another_persons_task_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_task_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ana_id = ana.user_id();
    let (ben, form) = with_a_good_task_form(ana.signed_up_as("ben@example.test").await).await;
    let missing = crate::shared::test::fill_path("/tasks/{id}");

    for path in [format!("/tasks/{}", theirs.id), missing] {
        assert_eq!(ben.get(&path).await.status, 404, "{path}");
        assert_eq!(ben.get(&format!("{path}/edit")).await.status, 404, "{path}");
        assert_eq!(
            ben.htmx_form("PUT", &path, &form).await.status,
            404,
            "{path}"
        );
        assert_eq!(ben.request("DELETE", &path).await.status, 404, "{path}");
    }
    let repo = sqlite_task_repo::SqliteTaskRepo::new(ben.pool.clone());
    assert_eq!(repo.get(&ana_id, theirs.id).await.unwrap(), Some(theirs));
}

/// A form sent from another site's page is refused on every route that changes something.
#[tokio::test]
async fn tasks_refuse_forms_from_another_site() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_task_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_task_form(app).await;
    let path = format!("/tasks/{}", stored.id);

    let added = app.form_from_another_site("POST", "/tasks", &form).await;
    let saved = app.form_from_another_site("PUT", &path, &form).await;
    let deleted = app.form_from_another_site("DELETE", &path, &form).await;

    assert_eq!(
        [added.status, saved.status, deleted.status],
        [403, 403, 403]
    );
    assert_eq!(stored_tasks(&app).await, vec![stored]);
}

#[tokio::test]
async fn page_2_of_tasks_shows_the_rows_after_the_first_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    for _ in 0..=list_tasks::PAGE_SIZE {
        sqlite_task_repo::sample(&app.pool, &app.user_id())
            .await
            .unwrap();
    }
    let stored = stored_tasks(&app).await;
    let newest = format!(r#"id="task-{}""#, stored[0].id);
    let oldest = format!(r#"id="task-{}""#, stored[stored.len() - 1].id);

    let first = app.get("/tasks").await.body;
    let second = app.get("/tasks?page=2").await.body;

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
async fn show_hours_trend_answers() {
    let app = TestApp::new()
        .await
        .signed_up_as("someone@example.test")
        .await;

    let response = app.get("/tasks/trend").await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(response.body.contains("<html"), "{}", response.body);
}
