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
async fn the_projects_page_shows_the_persons_projects() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get("/projects").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let row = format!(r#"id="project-{}""#, stored.id);
    assert!(response.body.contains(&row), "{}", response.body);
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
async fn sending_the_project_form_by_htmx_answers_a_blank_form_and_the_new_row() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_project_form(app).await;

    let response = app.htmx_form("POST", "/projects", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let stored = stored_projects(&app).await;
    assert_eq!(stored.len(), 1);
    let row = format!(r#"id="project-{}""#, stored[0].id);
    assert!(
        response.body.contains(r#"id="project-new""#),
        "{}",
        response.body
    );
    assert!(response.body.contains(&row), "{}", response.body);
    assert!(!response.body.contains("<html"), "a component, not a page");
}

#[tokio::test]
async fn sending_the_project_form_without_htmx_goes_back_to_the_list() {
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

/// Over htmx, the next blank form a hosted form gets still knows where it lives.
#[tokio::test]
async fn the_project_form_sent_from_another_page_by_htmx_keeps_its_return_to() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_project_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.htmx_form("POST", "/projects", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let kept = r#"name="return_to" value="/elsewhere/7""#;
    assert!(response.body.contains(kept), "{}", response.body);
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

#[tokio::test]
async fn the_project_form_with_a_bad_name_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_project_form(app).await;
    let form = crate::shared::test::with_field(form, "name", " ");

    let response = app.htmx_form("POST", "/projects", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(response.body.contains("Fill this in"), "{}", response.body);
    assert!(
        response.body.contains(r#"id="project-new""#),
        "the form, again"
    );
    assert!(stored_projects(&app).await.is_empty());
}

#[tokio::test]
async fn another_persons_project_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_project_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ana_id = ana.user_id();
    let (ben, form) = with_a_good_project_form(ana.signed_up_as("ben@example.test").await).await;
    let path = format!("/projects/{}", theirs.id);

    assert_eq!(ben.htmx_get(&format!("{path}/edit")).await.status, 404);
    assert_eq!(ben.htmx_form("PUT", &path, &form).await.status, 404);
    assert_eq!(ben.request("DELETE", &path).await.status, 404);
    let repo = sqlite_project_repo::SqliteProjectRepo::new(ben.pool.clone());
    assert_eq!(repo.get(&ana_id, theirs.id).await.unwrap(), Some(theirs));
}

#[tokio::test]
async fn editing_project_rows_in_place_saves_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_project_form(app).await;
    let path = format!("/projects/{}", stored.id);

    let edit = app.htmx_get(&format!("{path}/edit")).await;
    assert_eq!(edit.status, 200, "{}", edit.body);
    assert!(
        edit.body.contains(&format!(r#"hx-put="{path}""#)),
        "{}",
        edit.body
    );

    let saved = app.htmx_form("PUT", &path, &form).await;
    assert_eq!(saved.status, 200, "{}", saved.body);
    let row = format!(r#"id="project-{}""#, stored.id);
    assert!(saved.body.contains(&row), "{}", saved.body);
    let changed = stored_projects(&app).await;
    assert_eq!(ProjectForm::from(&changed[0]).pairs(), form);
}

#[tokio::test]
async fn deleting_project_rows_removes_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app
        .request("DELETE", &format!("/projects/{}", stored.id))
        .await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(stored_projects(&app).await.is_empty());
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
#[tokio::test]
async fn show_project_answers() {
    let app = TestApp::new()
        .await
        .signed_up_as("someone@example.test")
        .await;
    let project = sqlite_project_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get(&format!("/projects/{}", project.id)).await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(response.body.contains(&project.name), "{}", response.body);
}

/// The project page hosts the add-task form: it posts to `/tasks`, comes back to the page, and
/// has the project chosen.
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
    assert!(
        response.body.contains(r#"hx-post="/tasks""#),
        "{}",
        response.body
    );
    assert!(response.body.contains(&returns), "{}", response.body);
    assert!(response.body.contains(&chosen), "{}", response.body);
}

#[tokio::test]
async fn another_persons_project_page_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_project_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ben = ana.signed_up_as("ben@example.test").await;

    let response = ben.get(&format!("/projects/{}", theirs.id)).await;

    assert_eq!(response.status, 404);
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
async fn the_milestones_page_shows_the_persons_milestones() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app.get("/milestones").await;

    assert_eq!(response.status, 200, "{}", response.body);
    let row = format!(r#"id="milestone-{}""#, stored.id);
    assert!(response.body.contains(&row), "{}", response.body);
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
async fn sending_the_milestone_form_by_htmx_answers_a_blank_form_and_the_new_row() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_milestone_form(app).await;

    let response = app.htmx_form("POST", "/milestones", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let stored = stored_milestones(&app).await;
    assert_eq!(stored.len(), 1);
    let row = format!(r#"id="milestone-{}""#, stored[0].id);
    assert!(
        response.body.contains(r#"id="milestone-new""#),
        "{}",
        response.body
    );
    assert!(response.body.contains(&row), "{}", response.body);
    assert!(!response.body.contains("<html"), "a component, not a page");
}

#[tokio::test]
async fn sending_the_milestone_form_without_htmx_goes_back_to_the_list() {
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

/// Over htmx, the next blank form a hosted form gets still knows where it lives.
#[tokio::test]
async fn the_milestone_form_sent_from_another_page_by_htmx_keeps_its_return_to() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_milestone_form(app).await;
    let form = [form, vec![("return_to", "/elsewhere/7".to_string())]].concat();

    let response = app.htmx_form("POST", "/milestones", &form).await;

    assert_eq!(response.status, 200, "{}", response.body);
    let kept = r#"name="return_to" value="/elsewhere/7""#;
    assert!(response.body.contains(kept), "{}", response.body);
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

#[tokio::test]
async fn the_milestone_form_with_a_bad_project_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_milestone_form(app).await;
    let form = crate::shared::test::with_field(form, "project_id", "x");

    let response = app.htmx_form("POST", "/milestones", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(response.body.contains("Choose one"), "{}", response.body);
    assert!(
        response.body.contains(r#"id="milestone-new""#),
        "the form, again"
    );
    assert!(stored_milestones(&app).await.is_empty());
}

#[tokio::test]
async fn the_milestone_form_with_a_bad_title_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_milestone_form(app).await;
    let form = crate::shared::test::with_field(form, "title", " ");

    let response = app.htmx_form("POST", "/milestones", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(response.body.contains("Fill this in"), "{}", response.body);
    assert!(
        response.body.contains(r#"id="milestone-new""#),
        "the form, again"
    );
    assert!(stored_milestones(&app).await.is_empty());
}

#[tokio::test]
async fn the_milestone_form_with_a_bad_due_on_comes_back_with_its_message() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let (app, form) = with_a_good_milestone_form(app).await;
    let form = crate::shared::test::with_field(form, "due_on", "27/11/2026");

    let response = app.htmx_form("POST", "/milestones", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Enter a date like 2026-11-27"),
        "{}",
        response.body
    );
    assert!(
        response.body.contains(r#"id="milestone-new""#),
        "the form, again"
    );
    assert!(stored_milestones(&app).await.is_empty());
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

    let response = ben.htmx_form("POST", "/milestones", &form).await;

    assert_eq!(response.status, 422, "{}", response.body);
    assert!(
        response.body.contains("Choose one of yours"),
        "{}",
        response.body
    );
    assert!(stored_milestones(&ben).await.is_empty());
}

#[tokio::test]
async fn another_persons_milestone_is_not_found() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    let theirs = sqlite_milestone_repo::sample(&ana.pool, &ana.user_id())
        .await
        .unwrap();
    let ana_id = ana.user_id();
    let (ben, form) = with_a_good_milestone_form(ana.signed_up_as("ben@example.test").await).await;
    let path = format!("/milestones/{}", theirs.id);

    assert_eq!(ben.htmx_get(&format!("{path}/edit")).await.status, 404);
    assert_eq!(ben.htmx_form("PUT", &path, &form).await.status, 404);
    assert_eq!(ben.request("DELETE", &path).await.status, 404);
    let repo = sqlite_milestone_repo::SqliteMilestoneRepo::new(ben.pool.clone());
    assert_eq!(repo.get(&ana_id, theirs.id).await.unwrap(), Some(theirs));
}

#[tokio::test]
async fn editing_milestone_rows_in_place_saves_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();
    let (app, form) = with_a_good_milestone_form(app).await;
    let path = format!("/milestones/{}", stored.id);

    let edit = app.htmx_get(&format!("{path}/edit")).await;
    assert_eq!(edit.status, 200, "{}", edit.body);
    assert!(
        edit.body.contains(&format!(r#"hx-put="{path}""#)),
        "{}",
        edit.body
    );

    let saved = app.htmx_form("PUT", &path, &form).await;
    assert_eq!(saved.status, 200, "{}", saved.body);
    let row = format!(r#"id="milestone-{}""#, stored.id);
    assert!(saved.body.contains(&row), "{}", saved.body);
    let changed = stored_milestones(&app).await;
    assert_eq!(MilestoneForm::from(&changed[0]).pairs(), form);
}

#[tokio::test]
async fn deleting_milestone_rows_removes_them() {
    let app = TestApp::new().await.signed_up_as("ana@example.test").await;
    let stored = sqlite_milestone_repo::sample(&app.pool, &app.user_id())
        .await
        .unwrap();

    let response = app
        .request("DELETE", &format!("/milestones/{}", stored.id))
        .await;

    assert_eq!(response.status, 200, "{}", response.body);
    assert!(stored_milestones(&app).await.is_empty());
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
