use crate::features::projects::adapters::components::milestone_form::MilestoneForm;
use crate::features::projects::adapters::components::project_form::ProjectForm;
use crate::features::projects::adapters::sqlite_milestone_repo;
use crate::features::projects::adapters::sqlite_project_repo;
use crate::features::projects::ports::milestone_repo::MilestoneRepo;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::features::projects::usecases::list_milestones;
use crate::features::projects::usecases::list_projects;
use crate::shared::test::TestApp;

/// axum refuses two handlers for the same method and path when the router is built, so building
/// it is the test.
#[tokio::test]
async fn its_routes_do_not_overlap() {
    let _routes = super::routes();
    let _app = TestApp::new().await;
}

/// `app` and a new project form every rule accepts: the fields of a sample row, whose
/// references are stored first as the signed-in person's own rows. The sample row is removed
/// again, so its values are free for a new one.
async fn with_a_good_project_form(app: TestApp) -> (TestApp, Vec<(&'static str, String)>) {
    let template = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    sqlite_project_repo::SqliteProjectRepo::new(app.pool.clone())
        .delete(&app.user_id(), template.id)
        .await
        .unwrap();
    let form = ProjectForm::from(&template).pairs();
    (app, form)
}

/// The person's projects, newest first, as stored.
async fn stored_projects(
    app: &TestApp,
) -> Vec<crate::features::projects::domain::project::Project> {
    sqlite_project_repo::SqliteProjectRepo::new(app.pool.clone())
        .list(&app.user_id(), 1000, 0)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_projects_page_lists_the_persons_projects_each_linking_to_its_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get("/projects").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let row = format!(r#"id="project-{}""#, stored.id);
    let link = format!(r#"href="/projects/{}""#, stored.id);
    assert!(response.body.contains(&row), "{}", response.body);
    assert!(response.body.contains(&link), "{}", response.body);
    assert!(
        response.body.contains(r#"href="/projects/new""#),
        "{}",
        response.body
    );
    assert!(
        !response.body.contains(r#"action="/projects""#),
        "no form in the list"
    );
    assert!(!response.body.contains(" hx-"), "{}", response.body);
}

#[tokio::test]
async fn the_nav_of_a_signed_in_person_links_to_the_projects_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;

    let response = app.get("/").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let link = r#"<a href="/projects">Projects</a>"#;
    assert!(response.body.contains(link), "{}", response.body);
}

#[tokio::test]
async fn the_new_project_page_is_a_plain_form_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;

    let response = app.get("/projects/new").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let form = r#"<form method="post" action="/projects">"#;
    assert!(response.body.contains(form), "{}", response.body);
    assert!(
        response.body.contains(r#"href="/projects">Cancel"#),
        "{}",
        response.body
    );
    assert!(!response.body.contains(" hx-"), "{}", response.body);
}

#[tokio::test]
async fn adding_a_project_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_project_form(app).await;

    let response = app.post_form("/projects", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/projects"));
    assert_eq!(stored_projects(&app).await.len(), 1);
}

/// A form hosted on another page of the site carries that page's path in `return_to`.
#[tokio::test]
async fn the_project_form_sent_from_another_page_goes_back_there() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_project_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.post_form("/projects", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/elsewhere/7"));
}

/// `return_to` never sends a person to another site: the form goes back to the list.
#[tokio::test]
async fn the_project_form_returning_to_another_site_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_project_form(app).await;
    let form = [form, vec![("return_to", "//evil.example".to_string())]].concat();

    let response = app.post_form("/projects", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/projects"));
}

/// A bad name brings back the new page, or the edit page, with its message, and
/// changes nothing.
#[tokio::test]
async fn the_project_form_with_a_bad_name_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_project_form(app).await;
    let form = crate::shared::test::with_field(form, "name", " ");
    let path = format!("/projects/{}", stored.id);

    let added = app.post_form("/projects", &form).await;
    let saved = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(added.status, 422, "{}", added.body);
    assert!(added.body.contains("Fill this in"), "{}", added.body);
    assert!(
        added.body.contains(r#"action="/projects""#),
        "the new page, again"
    );
    assert_eq!(saved.status, 422, "{}", saved.body);
    assert!(saved.body.contains("Fill this in"), "{}", saved.body);
    assert!(
        saved.body.contains(&format!(r#"hx-put="{path}""#)),
        "the edit page, again"
    );
    assert_eq!(stored_projects(&app).await, vec![stored]);
}

/// A second project of the person's with the same name comes back to
/// the new page with "Already taken" on the field.
#[tokio::test]
async fn adding_a_project_with_a_name_the_person_has_used_is_refused() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_project_form(app).await;
    let taken = ProjectForm::from(&stored).name;
    let form = crate::shared::test::with_field(form, "name", &taken);

    let response = app.post_form("/projects", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains(crate::shared::form::TAKEN),
        "{}",
        response.body
    );
    assert_eq!(stored_projects(&app).await.len(), 1);
}

#[tokio::test]
async fn the_project_page_shows_it_with_its_edit_link_and_delete_form() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let path = format!("/projects/{}", stored.id);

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
        response.body.contains(r#"href="/projects""#),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn the_edit_project_page_is_the_form_filled_in() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let path = format!("/projects/{}", stored.id);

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

/// htmx sends the edit form; the answer sends the browser to the project's page.
#[tokio::test]
async fn saving_a_project_goes_to_its_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_project_form(app).await;
    let path = format!("/projects/{}", stored.id);

    let response = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some(path.as_str()));
    let changed = stored_projects(&app).await;
    assert_eq!(ProjectForm::from(&changed[0]).pairs(), form);
}

#[tokio::test]
async fn deleting_a_project_goes_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let path = format!("/projects/{}", stored.id);

    let response = app.htmx_form("DELETE", &path, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some("/projects"));
    assert!(stored_projects(&app).await.is_empty());
}

/// A project other rows still name stays, and its page comes back with the reason.
#[tokio::test]
async fn deleting_a_project_in_use_shows_why_on_its_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    crate::shared::test::a_row_naming(&app.pool, "projects", &stored.id.to_string()).await;
    let path = format!("/projects/{}", stored.id);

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
    assert_eq!(stored_projects(&app).await, vec![stored]);
}

/// Another person's project, and one that is not there, are not found on every route
/// that takes an id, and stay as they are.
#[tokio::test]
async fn another_persons_project_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_project_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ana_id = ana.user_id();
    let (ben, form) = with_a_good_project_form(ana.signed_up_as("ben@example.test").await).await;
    let missing = crate::shared::test::fill_path("/projects/{id}");

    for path in [format!("/projects/{}", theirs.id), missing] {
        assert_eq!(ben.get(&path).await.status, 404, "{path}");
        assert_eq!(ben.get(&format!("{path}/edit")).await.status, 404, "{path}");
        assert_eq!(
            ben.htmx_form("PUT", &path, &form).await.status,
            404,
            "{path}"
        );
        assert_eq!(ben.request("DELETE", &path).await.status, 404, "{path}");
    }
    let repo = sqlite_project_repo::SqliteProjectRepo::new(ben.pool.clone());
    assert_eq!(repo.get(&ana_id, theirs.id).await.unwrap(), Some(theirs));
}

/// A form sent from another site's page is refused on every route that changes something.
#[tokio::test]
async fn projects_refuse_forms_from_another_site() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_project_form(app).await;
    let path = format!("/projects/{}", stored.id);

    let added = app.form_from_another_site("POST", "/projects", &form).await;
    let saved = app.form_from_another_site("PUT", &path, &form).await;
    let deleted = app.form_from_another_site("DELETE", &path, &form).await;

    assert_eq!(
        [added.status, saved.status, deleted.status],
        [403, 403, 403]
    );
    assert_eq!(stored_projects(&app).await, vec![stored]);
}

#[tokio::test]
async fn page_2_of_projects_shows_the_rows_after_the_first_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    for _ in 0..=list_projects::PAGE_SIZE {
        sqlite_project_repo::sample(&app.pool, &app.user_id())
            .await
            .unwrap();
    }
    let stored = stored_projects(&app).await;
    let newest = format!(r#"id="project-{}""#, stored[0].id);
    let oldest = format!(r#"id="project-{}""#, stored[stored.len() - 1].id);

    let first = app.get("/projects").await.body;
    let second = app.get("/projects?page=2").await.body;

    assert!(
        first.contains(&newest) && !first.contains(&oldest),
        "{first}"
    );
    assert!(
        second.contains(&oldest) && !second.contains(&newest),
        "{second}"
    );
}

/// `app` and a new milestone form every rule accepts: the fields of a sample row, whose
/// references are stored first as the signed-in person's own rows. The sample row is removed
/// again, so its values are free for a new one.
async fn with_a_good_milestone_form(app: TestApp) -> (TestApp, Vec<(&'static str, String)>) {
    let template = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    sqlite_milestone_repo::SqliteMilestoneRepo::new(app.pool.clone())
        .delete(&app.user_id(), template.id)
        .await
        .unwrap();
    let form = MilestoneForm::from(&template).pairs();
    (app, form)
}

/// The person's milestones, newest first, as stored.
async fn stored_milestones(
    app: &TestApp,
) -> Vec<crate::features::projects::domain::milestone::Milestone> {
    sqlite_milestone_repo::SqliteMilestoneRepo::new(app.pool.clone())
        .list(&app.user_id(), 1000, 0)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_milestones_page_lists_the_persons_milestones_each_linking_to_its_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get("/milestones").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let row = format!(r#"id="milestone-{}""#, stored.id);
    let link = format!(r#"href="/milestones/{}""#, stored.id);
    assert!(response.body.contains(&row), "{}", response.body);
    assert!(response.body.contains(&link), "{}", response.body);
    assert!(
        response.body.contains(r#"href="/milestones/new""#),
        "{}",
        response.body
    );
    assert!(
        !response.body.contains(r#"action="/milestones""#),
        "no form in the list"
    );
    assert!(!response.body.contains(" hx-"), "{}", response.body);
}

#[tokio::test]
async fn the_nav_of_a_signed_in_person_links_to_the_milestones_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;

    let response = app.get("/").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let link = r#"<a href="/milestones">Milestones</a>"#;
    assert!(response.body.contains(link), "{}", response.body);
}

#[tokio::test]
async fn the_new_milestone_page_is_a_plain_form_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;

    let response = app.get("/milestones/new").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let form = r#"<form method="post" action="/milestones">"#;
    assert!(response.body.contains(form), "{}", response.body);
    assert!(
        response.body.contains(r#"href="/milestones">Cancel"#),
        "{}",
        response.body
    );
    assert!(!response.body.contains(" hx-"), "{}", response.body);
}

#[tokio::test]
async fn adding_a_milestone_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_milestone_form(app).await;

    let response = app.post_form("/milestones", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/milestones"));
    assert_eq!(stored_milestones(&app).await.len(), 1);
}

/// A form hosted on another page of the site carries that page's path in `return_to`.
#[tokio::test]
async fn the_milestone_form_sent_from_another_page_goes_back_there() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_milestone_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.post_form("/milestones", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/elsewhere/7"));
}

/// `return_to` never sends a person to another site: the form goes back to the list.
#[tokio::test]
async fn the_milestone_form_returning_to_another_site_goes_back_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_milestone_form(app).await;
    let form = [form, vec![("return_to", "//evil.example".to_string())]].concat();

    let response = app.post_form("/milestones", &form).await;

    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(response.header("location"), Some("/milestones"));
}

/// A bad project brings back the new page, or the edit page, with its message, and
/// changes nothing.
#[tokio::test]
async fn the_milestone_form_with_a_bad_project_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_milestone_form(app).await;
    let form = crate::shared::test::with_field(form, "project_id", "x");
    let path = format!("/milestones/{}", stored.id);

    let added = app.post_form("/milestones", &form).await;
    let saved = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(added.status, 422, "{}", added.body);
    assert!(added.body.contains("Choose one"), "{}", added.body);
    assert!(
        added.body.contains(r#"action="/milestones""#),
        "the new page, again"
    );
    assert_eq!(saved.status, 422, "{}", saved.body);
    assert!(saved.body.contains("Choose one"), "{}", saved.body);
    assert!(
        saved.body.contains(&format!(r#"hx-put="{path}""#)),
        "the edit page, again"
    );
    assert_eq!(stored_milestones(&app).await, vec![stored]);
}

/// A bad title brings back the new page, or the edit page, with its message, and
/// changes nothing.
#[tokio::test]
async fn the_milestone_form_with_a_bad_title_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_milestone_form(app).await;
    let form = crate::shared::test::with_field(form, "title", " ");
    let path = format!("/milestones/{}", stored.id);

    let added = app.post_form("/milestones", &form).await;
    let saved = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(added.status, 422, "{}", added.body);
    assert!(added.body.contains("Fill this in"), "{}", added.body);
    assert!(
        added.body.contains(r#"action="/milestones""#),
        "the new page, again"
    );
    assert_eq!(saved.status, 422, "{}", saved.body);
    assert!(saved.body.contains("Fill this in"), "{}", saved.body);
    assert!(
        saved.body.contains(&format!(r#"hx-put="{path}""#)),
        "the edit page, again"
    );
    assert_eq!(stored_milestones(&app).await, vec![stored]);
}

/// A bad due on brings back the new page, or the edit page, with its message, and
/// changes nothing.
#[tokio::test]
async fn the_milestone_form_with_a_bad_due_on_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_milestone_form(app).await;
    let form = crate::shared::test::with_field(form, "due_on", "27/11/2026");
    let path = format!("/milestones/{}", stored.id);

    let added = app.post_form("/milestones", &form).await;
    let saved = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(added.status, 422, "{}", added.body);
    assert!(
        added.body.contains("Enter a date like 2026-11-27"),
        "{}",
        added.body
    );
    assert!(
        added.body.contains(r#"action="/milestones""#),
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
    assert_eq!(stored_milestones(&app).await, vec![stored]);
}

#[tokio::test]
async fn the_milestone_form_naming_another_persons_project_is_refused() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs =
        crate::features::projects::adapters::sqlite_project_repo::sample(&ana.pool, &ana.user_id())
            .await
            .unwrap();
    let (ben, form) = with_a_good_milestone_form(ana.signed_up_as("ben@example.test").await).await;
    let form = crate::shared::test::with_field(form, "project_id", &theirs.id.to_string());

    let response = ben.post_form("/milestones", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Choose one of yours"),
        "{}",
        response.body
    );
    assert!(stored_milestones(&ben).await.is_empty());
}

#[tokio::test]
async fn the_milestone_page_shows_it_with_its_edit_link_and_delete_form() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let path = format!("/milestones/{}", stored.id);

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
        response.body.contains(r#"href="/milestones""#),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn the_edit_milestone_page_is_the_form_filled_in() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let path = format!("/milestones/{}", stored.id);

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

/// htmx sends the edit form; the answer sends the browser to the milestone's page.
#[tokio::test]
async fn saving_a_milestone_goes_to_its_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_milestone_form(app).await;
    let path = format!("/milestones/{}", stored.id);

    let response = app.htmx_form("PUT", &path, &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some(path.as_str()));
    let changed = stored_milestones(&app).await;
    assert_eq!(MilestoneForm::from(&changed[0]).pairs(), form);
}

#[tokio::test]
async fn deleting_a_milestone_goes_to_the_list() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let path = format!("/milestones/{}", stored.id);

    let response = app.htmx_form("DELETE", &path, &[] as &[(&str, &str)]).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("hx-redirect"), Some("/milestones"));
    assert!(stored_milestones(&app).await.is_empty());
}

/// A milestone other rows still name stays, and its page comes back with the reason.
#[tokio::test]
async fn deleting_a_milestone_in_use_shows_why_on_its_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    crate::shared::test::a_row_naming(&app.pool, "milestones", &stored.id.to_string()).await;
    let path = format!("/milestones/{}", stored.id);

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
    assert_eq!(stored_milestones(&app).await, vec![stored]);
}

/// Another person's milestone, and one that is not there, are not found on every route
/// that takes an id, and stay as they are.
#[tokio::test]
async fn another_persons_milestone_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_milestone_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ana_id = ana.user_id();
    let (ben, form) = with_a_good_milestone_form(ana.signed_up_as("ben@example.test").await).await;
    let missing = crate::shared::test::fill_path("/milestones/{id}");

    for path in [format!("/milestones/{}", theirs.id), missing] {
        assert_eq!(ben.get(&path).await.status, 404, "{path}");
        assert_eq!(ben.get(&format!("{path}/edit")).await.status, 404, "{path}");
        assert_eq!(
            ben.htmx_form("PUT", &path, &form).await.status,
            404,
            "{path}"
        );
        assert_eq!(ben.request("DELETE", &path).await.status, 404, "{path}");
    }
    let repo = sqlite_milestone_repo::SqliteMilestoneRepo::new(ben.pool.clone());
    assert_eq!(repo.get(&ana_id, theirs.id).await.unwrap(), Some(theirs));
}

/// A form sent from another site's page is refused on every route that changes something.
#[tokio::test]
async fn milestones_refuse_forms_from_another_site() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_milestone_form(app).await;
    let path = format!("/milestones/{}", stored.id);

    let added = app
        .form_from_another_site("POST", "/milestones", &form)
        .await;
    let saved = app.form_from_another_site("PUT", &path, &form).await;
    let deleted = app.form_from_another_site("DELETE", &path, &form).await;

    assert_eq!(
        [added.status, saved.status, deleted.status],
        [403, 403, 403]
    );
    assert_eq!(stored_milestones(&app).await, vec![stored]);
}

#[tokio::test]
async fn page_2_of_milestones_shows_the_rows_after_the_first_page() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    for _ in 0..=list_milestones::PAGE_SIZE {
        sqlite_milestone_repo::sample(&app.pool, &app.user_id())
            .await
            .unwrap();
    }
    let stored = stored_milestones(&app).await;
    let newest = format!(r#"id="milestone-{}""#, stored[0].id);
    let oldest = format!(r#"id="milestone-{}""#, stored[stored.len() - 1].id);

    let first = app.get("/milestones").await.body;
    let second = app.get("/milestones?page=2").await.body;

    assert!(
        first.contains(&newest) && !first.contains(&oldest),
        "{first}"
    );
    assert!(
        second.contains(&oldest) && !second.contains(&newest),
        "{second}"
    );
}

/// The project page hosts the add-task form: a plain post to `/tasks`, which comes back to the
/// page, with the project chosen.
#[tokio::test]
async fn the_project_page_adds_a_task_to_its_project() {
    let app = TestApp::new()
        .await
        .signed_up_as("someone@example.test")
        .await;
    let project = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let here = format!("/projects/{}", project.id);

    let response = app.get(&here).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let returns = format!(r#"name="return_to" value="{here}""#);
    let chosen = format!(r#"value="{}" selected"#, project.id);
    let form = r#"<form method="post" action="/tasks">"#;
    assert!(response.body.contains(form), "{}", response.body);
    assert!(response.body.contains(&returns), "{}", response.body);
    assert!(response.body.contains(&chosen), "{}", response.body);
}
