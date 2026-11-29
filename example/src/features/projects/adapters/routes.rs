//! The projects routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::projects::adapters::components::milestone_form::MilestoneForm;
use crate::features::projects::adapters::components::milestone_form::MilestoneFormOptions;
use crate::features::projects::adapters::components::milestone_form::MilestoneFormRow;
use crate::features::projects::adapters::components::milestone_row::MilestoneRow;
use crate::features::projects::adapters::components::project_form::ProjectForm;
use crate::features::projects::adapters::components::project_form::ProjectFormOptions;
use crate::features::projects::adapters::components::project_form::ProjectFormRow;
use crate::features::projects::adapters::components::project_row::ProjectRow;
use crate::features::projects::adapters::pages::milestones_index::MilestonesIndexPage;
use crate::features::projects::adapters::pages::project_show::{self, ProjectShowPage};
use crate::features::projects::adapters::pages::projects_index::ProjectsIndexPage;
use crate::features::projects::domain::milestone::MilestoneId;
use crate::features::projects::domain::milestone::MilestoneInput;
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
use crate::shared::htmx::HxRequest;
use crate::shared::layout::Layout;
use crate::shared::paging::PageNumber;
use crate::shared::paging::PageQuery;
use askama::Template;
use axum::Router;
use axum::extract::Form;
use axum::extract::Path;
use axum::extract::Query;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::get;
use axum::routing::put;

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
        .route(
            "/milestones/{id}",
            put(save_milestone).delete(remove_milestone),
        )
        .route("/milestones/{id}/edit", get(edit_milestone))
        .route("/projects/{id}", get(show_project))
        .route("/projects", get(show_projects).post(add_project))
        .route("/projects/{id}", put(save_project).delete(remove_project))
        .route("/projects/{id}/edit", get(edit_project))
}

/// `GET /projects`: the person's projects, newest first, a page at a time
/// (`?page=2`), under the form that adds one.
async fn show_projects(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing = list_projects(state.project_repo.as_ref(), &user.id, query.page_number()).await?;
    let options = ProjectFormOptions::from(project_form_choices(&user.id).await?);
    let new_row = ProjectFormRow::to_add("/projects", options);
    Ok(ProjectsIndexPage::new(layout, listing, new_row).into_response())
}

/// `POST /projects`: htmx gets a blank form and the new row, in place of the form; a plain
/// form goes back to the list. A form that does not read, or breaks a rule, comes back with its
/// messages, `422`. A form hosted on another page of this site (its `return_to`, checked by
/// `htmx::local_path`) goes back to that page instead, and its next blank form keeps the
/// references just sent; any other `return_to` is ignored.
async fn add_project(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    hx: HxRequest,
    Form(form): Form<ProjectForm>,
) -> Result<Response, AppError> {
    let options = ProjectFormOptions::from(project_form_choices(&user.id).await?);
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
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/projects")
        .to_string();
    let new_row = ProjectFormRow::to_add("/projects", options.clone()).after_adding(&form);
    match (created, hx) {
        (Ok(project), HxRequest::Htmx) => {
            let row = ProjectRow { project, options };
            htmx::fragments([new_row.render(), row.render()])
        }
        (Ok(_), HxRequest::FullPage) => Ok(htmx::redirect(hx, &back_to)),
        (Err(CreateProjectError::Invalid(errors)), HxRequest::Htmx) => {
            let new_row = ProjectFormRow {
                form,
                errors,
                ..new_row
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, new_row).into_response())
        }
        (Err(CreateProjectError::Invalid(errors)), HxRequest::FullPage) => {
            let listing =
                list_projects(state.project_repo.as_ref(), &user.id, PageNumber::first()).await?;
            let new_row = ProjectFormRow {
                form,
                errors,
                ..new_row
            };
            let page = ProjectsIndexPage::new(layout, listing, new_row);
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        (Err(error), _) => Err(error.into()),
    }
}

/// `GET /projects/{id}/edit`: the row as a form, filled in; `404` when it is not one of the
/// person's.
async fn edit_project(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<ProjectId>,
) -> Result<Response, AppError> {
    let project = find_project(state.project_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = ProjectFormOptions::from(project_form_choices(&user.id).await?);
    let form = ProjectForm::from(&project);
    let row = ProjectFormRow::to_edit(id, form, &format!("/projects/{id}"), options);
    Ok(row.into_response())
}

/// `PUT /projects/{id}`: the changed row, or the form again with its messages, `422`; `404`
/// when it is not one of the person's.
async fn save_project(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<ProjectId>,
    Form(form): Form<ProjectForm>,
) -> Result<Response, AppError> {
    let options = ProjectFormOptions::from(project_form_choices(&user.id).await?);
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
    match updated {
        Ok(project) => Ok(ProjectRow { project, options }.into_response()),
        Err(UpdateProjectError::Invalid(errors)) => {
            let action = format!("/projects/{id}");
            let row = ProjectFormRow {
                errors,
                ..ProjectFormRow::to_edit(id, form, &action, options)
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, row).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /projects/{id}`: `200` and nothing, which htmx's `delete` swap takes as the sign
/// to remove the row (it would swap nothing for a `204`); `404` when it is not one of the
/// person's.
async fn remove_project(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<ProjectId>,
) -> Result<Response, AppError> {
    delete_project(state.project_repo.as_ref(), &user.id, id).await?;
    Ok(StatusCode::OK.into_response())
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
            DeleteProjectError::Repo(error) => error.into(),
        }
    }
}

/// `GET /projects/{id}`: the project, with the form that adds a task to it and comes back here.
async fn show_project(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ProjectId>,
) -> Result<Response, AppError> {
    let project = find_project(state.project_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options =
        TaskFormOptions::from(task_form_choices(state.project_repo.as_ref(), &user.id).await?);
    let task_form = project_show::task_form_row(options, id, &format!("/projects/{id}"));
    let page = ProjectShowPage {
        layout,
        project,
        task_form,
    };
    Ok(page.into_response())
}

/// `GET /milestones`: the person's milestones, newest first, a page at a time
/// (`?page=2`), under the form that adds one.
async fn show_milestones(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing =
        list_milestones(state.milestone_repo.as_ref(), &user.id, query.page_number()).await?;
    let options = MilestoneFormOptions::from(
        milestone_form_choices(state.project_repo.as_ref(), &user.id).await?,
    );
    let new_row = MilestoneFormRow::to_add("/milestones", options);
    Ok(MilestonesIndexPage::new(layout, listing, new_row).into_response())
}

/// `POST /milestones`: htmx gets a blank form and the new row, in place of the form; a plain
/// form goes back to the list. A form that does not read, or breaks a rule, comes back with its
/// messages, `422`. A form hosted on another page of this site (its `return_to`, checked by
/// `htmx::local_path`) goes back to that page instead, and its next blank form keeps the
/// references just sent; any other `return_to` is ignored.
async fn add_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    hx: HxRequest,
    Form(form): Form<MilestoneForm>,
) -> Result<Response, AppError> {
    let options = MilestoneFormOptions::from(
        milestone_form_choices(state.project_repo.as_ref(), &user.id).await?,
    );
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
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/milestones")
        .to_string();
    let new_row = MilestoneFormRow::to_add("/milestones", options.clone()).after_adding(&form);
    match (created, hx) {
        (Ok(milestone), HxRequest::Htmx) => {
            let row = MilestoneRow { milestone, options };
            htmx::fragments([new_row.render(), row.render()])
        }
        (Ok(_), HxRequest::FullPage) => Ok(htmx::redirect(hx, &back_to)),
        (Err(CreateMilestoneError::Invalid(errors)), HxRequest::Htmx) => {
            let new_row = MilestoneFormRow {
                form,
                errors,
                ..new_row
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, new_row).into_response())
        }
        (Err(CreateMilestoneError::Invalid(errors)), HxRequest::FullPage) => {
            let listing =
                list_milestones(state.milestone_repo.as_ref(), &user.id, PageNumber::first())
                    .await?;
            let new_row = MilestoneFormRow {
                form,
                errors,
                ..new_row
            };
            let page = MilestonesIndexPage::new(layout, listing, new_row);
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        (Err(error), _) => Err(error.into()),
    }
}

/// `GET /milestones/{id}/edit`: the row as a form, filled in; `404` when it is not one of the
/// person's.
async fn edit_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<MilestoneId>,
) -> Result<Response, AppError> {
    let milestone = find_milestone(state.milestone_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = MilestoneFormOptions::from(
        milestone_form_choices(state.project_repo.as_ref(), &user.id).await?,
    );
    let form = MilestoneForm::from(&milestone);
    let row = MilestoneFormRow::to_edit(id, form, &format!("/milestones/{id}"), options);
    Ok(row.into_response())
}

/// `PUT /milestones/{id}`: the changed row, or the form again with its messages, `422`; `404`
/// when it is not one of the person's.
async fn save_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<MilestoneId>,
    Form(form): Form<MilestoneForm>,
) -> Result<Response, AppError> {
    let options = MilestoneFormOptions::from(
        milestone_form_choices(state.project_repo.as_ref(), &user.id).await?,
    );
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
    match updated {
        Ok(milestone) => Ok(MilestoneRow { milestone, options }.into_response()),
        Err(UpdateMilestoneError::Invalid(errors)) => {
            let action = format!("/milestones/{id}");
            let row = MilestoneFormRow {
                errors,
                ..MilestoneFormRow::to_edit(id, form, &action, options)
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, row).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /milestones/{id}`: `200` and nothing, which htmx's `delete` swap takes as the sign
/// to remove the row (it would swap nothing for a `204`); `404` when it is not one of the
/// person's.
async fn remove_milestone(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<MilestoneId>,
) -> Result<Response, AppError> {
    delete_milestone(state.milestone_repo.as_ref(), &user.id, id).await?;
    Ok(StatusCode::OK.into_response())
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
            DeleteMilestoneError::Repo(error) => error.into(),
        }
    }
}
