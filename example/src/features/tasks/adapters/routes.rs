//! The tasks routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::tasks::adapters::components::hours_trend::HoursTrend;
use crate::features::tasks::adapters::components::task_form::TaskForm;
use crate::features::tasks::adapters::components::task_form::TaskFormOptions;
use crate::features::tasks::adapters::components::task_form::TaskFormRow;
use crate::features::tasks::adapters::components::task_row::TaskRow;
use crate::features::tasks::adapters::pages::tasks_index::TasksIndexPage;
use crate::features::tasks::adapters::pages::tasks_trend::TasksTrendPage;
use crate::features::tasks::domain::task::TaskId;
use crate::features::tasks::domain::task::TaskInput;
use crate::features::tasks::usecases::create_task::CreateTaskError;
use crate::features::tasks::usecases::create_task::create_task;
use crate::features::tasks::usecases::delete_task::DeleteTaskError;
use crate::features::tasks::usecases::delete_task::delete_task;
use crate::features::tasks::usecases::find_task::find_task;
use crate::features::tasks::usecases::hours_series::{
    HoursSeriesError, HoursSeriesInput, hours_series,
};
use crate::features::tasks::usecases::list_tasks::ListTasksError;
use crate::features::tasks::usecases::list_tasks::list_tasks;
use crate::features::tasks::usecases::task_form_choices::TaskFormChoices;
use crate::features::tasks::usecases::task_form_choices::task_form_choices;
use crate::features::tasks::usecases::update_task::UpdateTaskError;
use crate::features::tasks::usecases::update_task::update_task;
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
        .route("/tasks/trend", get(show_hours_trend))
        .route("/tasks", get(show_tasks).post(add_task))
        .route("/tasks/{id}", put(save_task).delete(remove_task))
        .route("/tasks/{id}/edit", get(edit_task))
}

/// `GET /tasks`: the person's tasks, newest first, a page at a time
/// (`?page=2`), under the form that adds one.
async fn show_tasks(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing = list_tasks(state.task_repo.as_ref(), &user.id, query.page_number()).await?;
    let options =
        TaskFormOptions::from(task_form_choices(state.project_repo.as_ref(), &user.id).await?);
    let new_row = TaskFormRow::to_add("/tasks", options);
    Ok(TasksIndexPage::new(layout, listing, new_row).into_response())
}

/// `POST /tasks`: htmx gets a blank form and the new row, in place of the form; a plain
/// form goes back to the list. A form that does not read, or breaks a rule, comes back with its
/// messages, `422`. A form hosted on another page of this site (its `return_to`, checked by
/// `htmx::local_path`) goes back to that page instead, and its next blank form keeps the
/// references just sent; any other `return_to` is ignored.
async fn add_task(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    hx: HxRequest,
    Form(form): Form<TaskForm>,
) -> Result<Response, AppError> {
    let options =
        TaskFormOptions::from(task_form_choices(state.project_repo.as_ref(), &user.id).await?);
    let created = match TaskInput::try_from(form.clone()) {
        Ok(input) => {
            create_task(
                state.task_repo.as_ref(),
                state.project_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                input,
            )
            .await
        }
        Err(errors) => Err(CreateTaskError::Invalid(errors)),
    };
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/tasks")
        .to_string();
    let new_row = TaskFormRow::to_add("/tasks", options.clone()).after_adding(&form);
    match (created, hx) {
        (Ok(task), HxRequest::Htmx) => {
            let row = TaskRow { task, options };
            htmx::fragments([new_row.render(), row.render()])
        }
        (Ok(_), HxRequest::FullPage) => Ok(htmx::redirect(hx, &back_to)),
        (Err(CreateTaskError::Invalid(errors)), HxRequest::Htmx) => {
            let new_row = TaskFormRow {
                form,
                errors,
                ..new_row
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, new_row).into_response())
        }
        (Err(CreateTaskError::Invalid(errors)), HxRequest::FullPage) => {
            let listing =
                list_tasks(state.task_repo.as_ref(), &user.id, PageNumber::first()).await?;
            let new_row = TaskFormRow {
                form,
                errors,
                ..new_row
            };
            let page = TasksIndexPage::new(layout, listing, new_row);
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        (Err(error), _) => Err(error.into()),
    }
}

/// `GET /tasks/{id}/edit`: the row as a form, filled in; `404` when it is not one of the
/// person's.
async fn edit_task(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<TaskId>,
) -> Result<Response, AppError> {
    let task = find_task(state.task_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options =
        TaskFormOptions::from(task_form_choices(state.project_repo.as_ref(), &user.id).await?);
    let form = TaskForm::from(&task);
    let row = TaskFormRow::to_edit(id, form, &format!("/tasks/{id}"), options);
    Ok(row.into_response())
}

/// `PUT /tasks/{id}`: the changed row, or the form again with its messages, `422`; `404`
/// when it is not one of the person's.
async fn save_task(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<TaskId>,
    Form(form): Form<TaskForm>,
) -> Result<Response, AppError> {
    let options =
        TaskFormOptions::from(task_form_choices(state.project_repo.as_ref(), &user.id).await?);
    let updated = match TaskInput::try_from(form.clone()) {
        Ok(input) => {
            update_task(
                state.task_repo.as_ref(),
                state.project_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                id,
                input,
            )
            .await
        }
        Err(errors) => Err(UpdateTaskError::Invalid(errors)),
    };
    match updated {
        Ok(task) => Ok(TaskRow { task, options }.into_response()),
        Err(UpdateTaskError::Invalid(errors)) => {
            let action = format!("/tasks/{id}");
            let row = TaskFormRow {
                errors,
                ..TaskFormRow::to_edit(id, form, &action, options)
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, row).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /tasks/{id}`: `200` and nothing, which htmx's `delete` swap takes as the sign
/// to remove the row (it would swap nothing for a `204`); `404` when it is not one of the
/// person's.
async fn remove_task(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<TaskId>,
) -> Result<Response, AppError> {
    delete_task(state.task_repo.as_ref(), &user.id, id).await?;
    Ok(StatusCode::OK.into_response())
}

/// The use case's choices are the form's options: the same lists, field by field.
impl From<TaskFormChoices> for TaskFormOptions {
    fn from(choices: TaskFormChoices) -> TaskFormOptions {
        let TaskFormChoices { project } = choices;
        TaskFormOptions { project }
    }
}

impl From<ListTasksError> for AppError {
    fn from(error: ListTasksError) -> AppError {
        match error {
            ListTasksError::Repo(error) => error.into(),
        }
    }
}

impl From<CreateTaskError> for AppError {
    fn from(error: CreateTaskError) -> AppError {
        match error {
            CreateTaskError::Invalid(errors) => AppError::Invalid(errors),
            CreateTaskError::Repo(error) => error.into(),
        }
    }
}

impl From<UpdateTaskError> for AppError {
    fn from(error: UpdateTaskError) -> AppError {
        match error {
            UpdateTaskError::NotFound => AppError::NotFound,
            UpdateTaskError::Invalid(errors) => AppError::Invalid(errors),
            UpdateTaskError::Repo(error) => error.into(),
        }
    }
}

impl From<DeleteTaskError> for AppError {
    fn from(error: DeleteTaskError) -> AppError {
        match error {
            DeleteTaskError::NotFound => AppError::NotFound,
            DeleteTaskError::Repo(error) => error.into(),
        }
    }
}

/// `GET /tasks/trend`.
async fn show_hours_trend(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let input = HoursSeriesInput { days: 30 };
    let points = hours_series(
        state.task_repo.as_ref(),
        &user.id,
        input,
        state.clock.as_ref(),
    )
    .await?;
    let chart = HoursTrend::new(points).chart;
    Ok(TasksTrendPage { layout, chart }.into_response())
}

impl From<HoursSeriesError> for AppError {
    fn from(error: HoursSeriesError) -> AppError {
        match error {
            HoursSeriesError::Repo(error) => error.into(),
        }
    }
}
