//! The projects routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::projects::adapters::components::milestone_form::MilestoneForm;
use crate::features::projects::adapters::components::milestone_form::MilestoneFormOptions;
use crate::features::projects::adapters::components::milestone_form::MilestoneFormView;
use crate::features::projects::adapters::components::project_form::ProjectForm;
use crate::features::projects::adapters::components::project_form::ProjectFormOptions;
use crate::features::projects::adapters::components::project_form::ProjectFormView;
use crate::features::projects::adapters::pages::milestone_edit::MilestoneEditPage;
use crate::features::projects::adapters::pages::milestone_new::MilestoneNewPage;
use crate::features::projects::adapters::pages::milestone_show::MilestoneShowPage;
use crate::features::projects::adapters::pages::milestones_index::MilestonesIndexPage;
use crate::features::projects::adapters::pages::project_edit::ProjectEditPage;
use crate::features::projects::adapters::pages::project_new::ProjectNewPage;
use crate::features::projects::adapters::pages::project_show::{self, ProjectShowPage};
use crate::features::projects::adapters::pages::projects_index::ProjectsIndexPage;
use crate::features::projects::domain::milestone::Milestone;
use crate::features::projects::domain::milestone::MilestoneId;
use crate::features::projects::domain::milestone::MilestoneInput;
use crate::features::projects::domain::project::Project;
use crate::features::projects::domain::project::ProjectId;
use crate::features::projects::domain::project::ProjectInput;
use crate::features::projects::usecases::create_milestone::CreateMilestoneError;
use crate::features::projects::usecases::create_milestone::create_milestone;
use crate::features::projects::usecases::create_project::CreateProjectError;
use crate::features::projects::usecases::create_project::create_project;
use crate::features::projects::usecases::delete_milestone::DeleteMilestoneError;
use crate::features::projects::usecases::delete_milestone::delete_milestone;
use crate::features::projects::usecases::delete_project::DeleteProjectError;
use crate::features::projects::usecases::delete_project::delete_project;
use crate::features::projects::usecases::find_milestone::find_milestone;
use crate::features::projects::usecases::find_project::find_project;
use crate::features::projects::usecases::list_milestones::ListMilestonesError;
use crate::features::projects::usecases::list_milestones::list_milestones;
use crate::features::projects::usecases::list_projects::ListProjectsError;
use crate::features::projects::usecases::list_projects::list_projects;
use crate::features::projects::usecases::milestone_form_choices::MilestoneFormChoices;
use crate::features::projects::usecases::milestone_form_choices::milestone_form_choices;
use crate::features::projects::usecases::project_form_choices::ProjectFormChoices;
use crate::features::projects::usecases::project_form_choices::project_form_choices;
use crate::features::projects::usecases::update_milestone::UpdateMilestoneError;
use crate::features::projects::usecases::update_milestone::update_milestone;
use crate::features::projects::usecases::update_project::UpdateProjectError;
use crate::features::projects::usecases::update_project::update_project;
use crate::features::tasks::adapters::components::task_form::TaskFormOptions;
use crate::features::tasks::usecases::task_form_choices::task_form_choices;
use crate::shared::error::AppError;
use crate::shared::htmx;
use crate::shared::layout::Layout;
use crate::shared::paging::PageQuery;
use axum::Router;
use axum::extract::Form;
use axum::extract::Path;
use axum::extract::Query;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::response::Redirect;
use axum::response::Response;
use axum::routing::get;

// The tests sit here, not at the end: `spellbook new endpoint` adds each handler at the end.
#[cfg(test)]
#[path = "routes_test.rs"]
mod tests;

// The comment inside the router is where `spellbook new crud` and `endpoint` add their route
// lines. Keep it: cargo fmt leaves a comment on a line of its own, but joins a lone
// `Router::new().route(...)` into one line that has no place to insert after.
pub fn routes() -> Router<AppState> {
    Router::new()
        // routes
        .route("/milestones", get(show_milestones).post(add_milestone))
        .route("/milestones/new", get(new_milestone))
        .route(
            "/milestones/{id}",
            get(show_milestone)
                .put(save_milestone)
                .delete(remove_milestone),
        )
        .route("/milestones/{id}/edit", get(edit_milestone))
        .route("/projects", get(show_projects).post(add_project))
        .route("/projects/new", get(new_project))
        .route(
            "/projects/{id}",
            get(show_project).put(save_project).delete(remove_project),
        )
        .route("/projects/{id}/edit", get(edit_project))
}

/// `GET /projects`: the person's projects, newest first, a page at a time
/// (`?page=2`), each row linking to its own page.
async fn show_projects(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing = list_projects(state.project_repo.as_ref(), &user.id, query.page_number()).await?;
    let options = project_form_options(&state, &user).await?;
    let page = ProjectsIndexPage {
        layout,
        listing,
        options,
    };
    Ok(page.into_response())
}

/// `GET /projects/new`: the blank form that adds a project; Cancel goes back to
/// the list.
async fn new_project(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let options = project_form_options(&state, &user).await?;
    let form = ProjectFormView::to_add("/projects", "/projects", options);
    Ok(ProjectNewPage { layout, form }.into_response())
}

/// `POST /projects`: adds the project and goes back to the list (`303`). A form
/// hosted on another page of this site (its `return_to`, checked by `htmx::local_path`) goes
/// back to that page instead; any other `return_to` is ignored. A form that does not read, or
/// breaks a rule, comes back as the new page with its values and messages, `422`.
async fn add_project(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Form(form): Form<ProjectForm>,
) -> Result<Response, AppError> {
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/projects")
        .to_string();
    let created = match ProjectInput::try_from(form.clone()) {
        Ok(input) => {
            create_project(
                state.project_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                input,
            )
            .await
        }
        Err(errors) => Err(CreateProjectError::Invalid(errors)),
    };
    match created {
        Ok(_) => Ok(Redirect::to(&back_to).into_response()),
        Err(CreateProjectError::Invalid(errors)) => {
            let options = project_form_options(&state, &user).await?;
            let form = ProjectFormView::to_add("/projects", &back_to, options)
                .prefilled(form)
                .with_errors(errors);
            let page = ProjectNewPage { layout, form };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `GET /projects/{id}`: the project's page; `404` when it is not one of the
/// person's.
async fn show_project(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ProjectId>,
) -> Result<Response, AppError> {
    let project = find_project(state.project_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let page = project_show_page(&state, &user, layout, project, None).await?;
    Ok(page.into_response())
}

/// The page of `project`, with `problem` above its fields when a delete was refused, and the
/// form that adds a task to it and comes back here. The one place the page is put together, so
/// a form added to it (`spellbook new embed-form`) is filled in here.
async fn project_show_page(
    state: &AppState,
    user: &CurrentUser,
    layout: Layout,
    project: Project,
    problem: Option<&'static str>,
) -> Result<ProjectShowPage, AppError> {
    let options = project_form_options(state, user).await?;
    let task_options =
        TaskFormOptions::from(task_form_choices(state.project_repo.as_ref(), &user.id).await?);
    let here = format!("/projects/{}", project.id);
    let task_form = project_show::task_form(task_options, project.id, &here);
    Ok(ProjectShowPage {
        layout,
        project,
        options,
        problem,
        task_form,
    })
}

/// `GET /projects/{id}/edit`: the form filled in; Cancel goes back to the
/// project's page. `404` when it is not one of the person's.
async fn edit_project(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ProjectId>,
) -> Result<Response, AppError> {
    let project = find_project(state.project_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = project_form_options(&state, &user).await?;
    let here = format!("/projects/{id}");
    let form = ProjectFormView::to_edit(&here, ProjectForm::from(&project), options);
    Ok(ProjectEditPage { layout, form }.into_response())
}

/// `PUT /projects/{id}`, sent by htmx from the edit page: saves the changes and answers
/// `200` with `HX-Redirect` to the project's page, which htmx loads as a whole page. A
/// form that does not read, or breaks a rule, comes back as the edit page with its values and
/// messages, `422`; `404` when it is not one of the person's.
async fn save_project(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ProjectId>,
    Form(form): Form<ProjectForm>,
) -> Result<Response, AppError> {
    let updated = match ProjectInput::try_from(form.clone()) {
        Ok(input) => {
            update_project(
                state.project_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                id,
                input,
            )
            .await
        }
        Err(errors) => Err(UpdateProjectError::Invalid(errors)),
    };
    let here = format!("/projects/{id}");
    match updated {
        Ok(_) => Ok(htmx::navigate_to(&here)),
        Err(UpdateProjectError::Invalid(errors)) => {
            let options = project_form_options(&state, &user).await?;
            let form = ProjectFormView::to_edit(&here, form, options).with_errors(errors);
            let page = ProjectEditPage { layout, form };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /projects/{id}`, sent by htmx from the project's page: removes it and
/// answers `200` with `HX-Redirect` to the list. One that other rows still point at stays, and
/// its page comes back with the reason, `409`; `404` when it is not one of the person's.
async fn remove_project(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ProjectId>,
) -> Result<Response, AppError> {
    match delete_project(state.project_repo.as_ref(), &user.id, id).await {
        Ok(()) => Ok(htmx::navigate_to("/projects")),
        Err(DeleteProjectError::InUse) => {
            let project = find_project(state.project_repo.as_ref(), &user.id, id)
                .await?
                .ok_or(AppError::NotFound)?;
            let problem = Some(project_in_use_text());
            let page = project_show_page(&state, &user, layout, project, problem).await?;
            Ok((StatusCode::CONFLICT, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// Why a project was not deleted.
fn project_in_use_text() -> &'static str {
    "Other rows still point at this project, so it was not deleted. Remove them first."
}

/// The choices of the form's `<select>`s: the person's own rows, one list per reference.
#[allow(
    unused_variables,
    reason = "a model without references reads no repository"
)]
async fn project_form_options(
    state: &AppState,
    user: &CurrentUser,
) -> Result<ProjectFormOptions, AppError> {
    let choices = project_form_choices(&user.id).await?;
    Ok(ProjectFormOptions::from(choices))
}

/// The use case's choices are the form's options: the same lists, field by field.
impl From<ProjectFormChoices> for ProjectFormOptions {
    fn from(choices: ProjectFormChoices) -> ProjectFormOptions {
        let ProjectFormChoices {} = choices;
        ProjectFormOptions {}
    }
}

impl From<ListProjectsError> for AppError {
    fn from(error: ListProjectsError) -> AppError {
        match error {
            ListProjectsError::Repo(error) => error.into(),
        }
    }
}

impl From<CreateProjectError> for AppError {
    fn from(error: CreateProjectError) -> AppError {
        match error {
            CreateProjectError::Invalid(errors) => AppError::Invalid(errors),
            CreateProjectError::Repo(error) => error.into(),
        }
    }
}

impl From<UpdateProjectError> for AppError {
    fn from(error: UpdateProjectError) -> AppError {
        match error {
            UpdateProjectError::NotFound => AppError::NotFound,
            UpdateProjectError::Invalid(errors) => AppError::Invalid(errors),
            UpdateProjectError::Repo(error) => error.into(),
        }
    }
}

impl From<DeleteProjectError> for AppError {
    fn from(error: DeleteProjectError) -> AppError {
        match error {
            DeleteProjectError::NotFound => AppError::NotFound,
            DeleteProjectError::InUse => {
                AppError::Internal("an in-use delete has its own page".to_string())
            }
            DeleteProjectError::Repo(error) => error.into(),
        }
    }
}

/// `GET /milestones`: the person's milestones, newest first, a page at a time
/// (`?page=2`), each row linking to its own page.
async fn show_milestones(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing =
        list_milestones(state.milestone_repo.as_ref(), &user.id, query.page_number()).await?;
    let options = milestone_form_options(&state, &user).await?;
    let page = MilestonesIndexPage {
        layout,
        listing,
        options,
    };
    Ok(page.into_response())
}

/// `GET /milestones/new`: the blank form that adds a milestone; Cancel goes back to
/// the list.
async fn new_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let options = milestone_form_options(&state, &user).await?;
    let form = MilestoneFormView::to_add("/milestones", "/milestones", options);
    Ok(MilestoneNewPage { layout, form }.into_response())
}

/// `POST /milestones`: adds the milestone and goes back to the list (`303`). A form
/// hosted on another page of this site (its `return_to`, checked by `htmx::local_path`) goes
/// back to that page instead; any other `return_to` is ignored. A form that does not read, or
/// breaks a rule, comes back as the new page with its values and messages, `422`.
async fn add_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Form(form): Form<MilestoneForm>,
) -> Result<Response, AppError> {
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/milestones")
        .to_string();
    let created = match MilestoneInput::try_from(form.clone()) {
        Ok(input) => {
            create_milestone(
                state.milestone_repo.as_ref(),
                state.project_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                input,
            )
            .await
        }
        Err(errors) => Err(CreateMilestoneError::Invalid(errors)),
    };
    match created {
        Ok(_) => Ok(Redirect::to(&back_to).into_response()),
        Err(CreateMilestoneError::Invalid(errors)) => {
            let options = milestone_form_options(&state, &user).await?;
            let form = MilestoneFormView::to_add("/milestones", &back_to, options)
                .prefilled(form)
                .with_errors(errors);
            let page = MilestoneNewPage { layout, form };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `GET /milestones/{id}`: the milestone's page; `404` when it is not one of the
/// person's.
async fn show_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<MilestoneId>,
) -> Result<Response, AppError> {
    let milestone = find_milestone(state.milestone_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let page = milestone_show_page(&state, &user, layout, milestone, None).await?;
    Ok(page.into_response())
}

/// The page of `milestone`, with `problem` above its fields when a delete was refused. The
/// one place the page is put together, so a form added to it (`spellbook new embed-form`) is
/// filled in here.
async fn milestone_show_page(
    state: &AppState,
    user: &CurrentUser,
    layout: Layout,
    milestone: Milestone,
    problem: Option<&'static str>,
) -> Result<MilestoneShowPage, AppError> {
    let options = milestone_form_options(state, user).await?;
    Ok(MilestoneShowPage {
        layout,
        milestone,
        options,
        problem,
    })
}

/// `GET /milestones/{id}/edit`: the form filled in; Cancel goes back to the
/// milestone's page. `404` when it is not one of the person's.
async fn edit_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<MilestoneId>,
) -> Result<Response, AppError> {
    let milestone = find_milestone(state.milestone_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = milestone_form_options(&state, &user).await?;
    let here = format!("/milestones/{id}");
    let form = MilestoneFormView::to_edit(&here, MilestoneForm::from(&milestone), options);
    Ok(MilestoneEditPage { layout, form }.into_response())
}

/// `PUT /milestones/{id}`, sent by htmx from the edit page: saves the changes and answers
/// `200` with `HX-Redirect` to the milestone's page, which htmx loads as a whole page. A
/// form that does not read, or breaks a rule, comes back as the edit page with its values and
/// messages, `422`; `404` when it is not one of the person's.
async fn save_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<MilestoneId>,
    Form(form): Form<MilestoneForm>,
) -> Result<Response, AppError> {
    let updated = match MilestoneInput::try_from(form.clone()) {
        Ok(input) => {
            update_milestone(
                state.milestone_repo.as_ref(),
                state.project_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                id,
                input,
            )
            .await
        }
        Err(errors) => Err(UpdateMilestoneError::Invalid(errors)),
    };
    let here = format!("/milestones/{id}");
    match updated {
        Ok(_) => Ok(htmx::navigate_to(&here)),
        Err(UpdateMilestoneError::Invalid(errors)) => {
            let options = milestone_form_options(&state, &user).await?;
            let form = MilestoneFormView::to_edit(&here, form, options).with_errors(errors);
            let page = MilestoneEditPage { layout, form };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /milestones/{id}`, sent by htmx from the milestone's page: removes it and
/// answers `200` with `HX-Redirect` to the list. One that other rows still point at stays, and
/// its page comes back with the reason, `409`; `404` when it is not one of the person's.
async fn remove_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<MilestoneId>,
) -> Result<Response, AppError> {
    match delete_milestone(state.milestone_repo.as_ref(), &user.id, id).await {
        Ok(()) => Ok(htmx::navigate_to("/milestones")),
        Err(DeleteMilestoneError::InUse) => {
            let milestone = find_milestone(state.milestone_repo.as_ref(), &user.id, id)
                .await?
                .ok_or(AppError::NotFound)?;
            let problem = Some(milestone_in_use_text());
            let page = milestone_show_page(&state, &user, layout, milestone, problem).await?;
            Ok((StatusCode::CONFLICT, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// Why a milestone was not deleted.
fn milestone_in_use_text() -> &'static str {
    "Other rows still point at this milestone, so it was not deleted. Remove them first."
}

/// The choices of the form's `<select>`s: the person's own rows, one list per reference.
#[allow(
    unused_variables,
    reason = "a model without references reads no repository"
)]
async fn milestone_form_options(
    state: &AppState,
    user: &CurrentUser,
) -> Result<MilestoneFormOptions, AppError> {
    let choices = milestone_form_choices(state.project_repo.as_ref(), &user.id).await?;
    Ok(MilestoneFormOptions::from(choices))
}

/// The use case's choices are the form's options: the same lists, field by field.
impl From<MilestoneFormChoices> for MilestoneFormOptions {
    fn from(choices: MilestoneFormChoices) -> MilestoneFormOptions {
        let MilestoneFormChoices { project } = choices;
        MilestoneFormOptions { project }
    }
}

impl From<ListMilestonesError> for AppError {
    fn from(error: ListMilestonesError) -> AppError {
        match error {
            ListMilestonesError::Repo(error) => error.into(),
        }
    }
}

impl From<CreateMilestoneError> for AppError {
    fn from(error: CreateMilestoneError) -> AppError {
        match error {
            CreateMilestoneError::Invalid(errors) => AppError::Invalid(errors),
            CreateMilestoneError::Repo(error) => error.into(),
        }
    }
}

impl From<UpdateMilestoneError> for AppError {
    fn from(error: UpdateMilestoneError) -> AppError {
        match error {
            UpdateMilestoneError::NotFound => AppError::NotFound,
            UpdateMilestoneError::Invalid(errors) => AppError::Invalid(errors),
            UpdateMilestoneError::Repo(error) => error.into(),
        }
    }
}

impl From<DeleteMilestoneError> for AppError {
    fn from(error: DeleteMilestoneError) -> AppError {
        match error {
            DeleteMilestoneError::NotFound => AppError::NotFound,
            DeleteMilestoneError::InUse => {
                AppError::Internal("an in-use delete has its own page".to_string())
            }
            DeleteMilestoneError::Repo(error) => error.into(),
        }
    }
}
