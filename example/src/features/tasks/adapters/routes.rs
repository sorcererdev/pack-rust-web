//! The tasks routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::tasks::adapters::components::hours_trend::HoursTrend;
use crate::features::tasks::adapters::components::task_form::TaskForm;
use crate::features::tasks::adapters::components::task_form::TaskFormOptions;
use crate::features::tasks::adapters::components::task_form::TaskFormView;
use crate::features::tasks::adapters::pages::task_edit::TaskEditPage;
use crate::features::tasks::adapters::pages::task_new::TaskNewPage;
use crate::features::tasks::adapters::pages::task_show::TaskShowPage;
use crate::features::tasks::adapters::pages::tasks_index::TasksIndexPage;
use crate::features::tasks::adapters::pages::tasks_trend::TasksTrendPage;
use crate::features::tasks::domain::task::Task;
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
        .route("/tasks/trend", get(show_hours_trend))
        .route("/tasks", get(show_tasks).post(add_task))
        .route("/tasks/new", get(new_task))
        .route(
            "/tasks/{id}",
            get(show_task).put(save_task).delete(remove_task),
        )
        .route("/tasks/{id}/edit", get(edit_task))
}

/// `GET /tasks`: the person's tasks, newest first, a page at a time
/// (`?page=2`), each row linking to its own page.
async fn show_tasks(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing = list_tasks(state.task_repo.as_ref(), &user.id, query.page_number()).await?;
    let options = task_form_options(&state, &user).await?;
    let page = TasksIndexPage {
        layout,
        listing,
        options,
    };
    Ok(page.into_response())
}

/// `GET /tasks/new`: the blank form that adds a task; Cancel goes back to
/// the list.
async fn new_task(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let options = task_form_options(&state, &user).await?;
    let form = TaskFormView::to_add("/tasks", "/tasks", options);
    Ok(TaskNewPage { layout, form }.into_response())
}

/// `POST /tasks`: adds the task and goes back to the list (`303`). A form
/// hosted on another page of this site (its `return_to`, checked by `htmx::local_path`) goes
/// back to that page instead; any other `return_to` is ignored. A form that does not read, or
/// breaks a rule, comes back as the new page with its values and messages, `422`.
async fn add_task(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Form(form): Form<TaskForm>,
) -> Result<Response, AppError> {
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/tasks")
        .to_string();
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
    match created {
        Ok(_) => Ok(Redirect::to(&back_to).into_response()),
        Err(CreateTaskError::Invalid(errors)) => {
            let options = task_form_options(&state, &user).await?;
            let form = TaskFormView::to_add("/tasks", &back_to, options)
                .prefilled(form)
                .with_errors(errors);
            let page = TaskNewPage { layout, form };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `GET /tasks/{id}`: the task's page; `404` when it is not one of the
/// person's.
async fn show_task(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<TaskId>,
) -> Result<Response, AppError> {
    let task = find_task(state.task_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let page = task_show_page(&state, &user, layout, task, None).await?;
    Ok(page.into_response())
}

/// The page of `task`, with `problem` above its fields when a delete was refused. The
/// one place the page is put together, so a form added to it (`spellbook new embed-form`) is
/// filled in here.
async fn task_show_page(
    state: &AppState,
    user: &CurrentUser,
    layout: Layout,
    task: Task,
    problem: Option<&'static str>,
) -> Result<TaskShowPage, AppError> {
    let options = task_form_options(state, user).await?;
    Ok(TaskShowPage {
        layout,
        task,
        options,
        problem,
    })
}

/// `GET /tasks/{id}/edit`: the form filled in; Cancel goes back to the
/// task's page. `404` when it is not one of the person's.
async fn edit_task(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<TaskId>,
) -> Result<Response, AppError> {
    let task = find_task(state.task_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = task_form_options(&state, &user).await?;
    let here = format!("/tasks/{id}");
    let form = TaskFormView::to_edit(&here, TaskForm::from(&task), options);
    Ok(TaskEditPage { layout, form }.into_response())
}

/// `PUT /tasks/{id}`, sent by htmx from the edit page: saves the changes and answers
/// `200` with `HX-Redirect` to the task's page, which htmx loads as a whole page. A
/// form that does not read, or breaks a rule, comes back as the edit page with its values and
/// messages, `422`; `404` when it is not one of the person's.
async fn save_task(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<TaskId>,
    Form(form): Form<TaskForm>,
) -> Result<Response, AppError> {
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
    let here = format!("/tasks/{id}");
    match updated {
        Ok(_) => Ok(htmx::navigate_to(&here)),
        Err(UpdateTaskError::Invalid(errors)) => {
            let options = task_form_options(&state, &user).await?;
            let form = TaskFormView::to_edit(&here, form, options).with_errors(errors);
            let page = TaskEditPage { layout, form };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /tasks/{id}`, sent by htmx from the task's page: removes it and
/// answers `200` with `HX-Redirect` to the list. One that other rows still point at stays, and
/// its page comes back with the reason, `409`; `404` when it is not one of the person's.
async fn remove_task(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<TaskId>,
) -> Result<Response, AppError> {
    match delete_task(state.task_repo.as_ref(), &user.id, id).await {
        Ok(()) => Ok(htmx::navigate_to("/tasks")),
        Err(DeleteTaskError::InUse) => {
            let task = find_task(state.task_repo.as_ref(), &user.id, id)
                .await?
                .ok_or(AppError::NotFound)?;
            let problem = Some(task_in_use_text());
            let page = task_show_page(&state, &user, layout, task, problem).await?;
            Ok((StatusCode::CONFLICT, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// Why a task was not deleted.
fn task_in_use_text() -> &'static str {
    "Other rows still point at this task, so it was not deleted. Remove them first."
}

/// The choices of the form's `<select>`s: the person's own rows, one list per reference.
#[allow(
    unused_variables,
    reason = "a model without references reads no repository"
)]
async fn task_form_options(
    state: &AppState,
    user: &CurrentUser,
) -> Result<TaskFormOptions, AppError> {
    let choices = task_form_choices(state.project_repo.as_ref(), &user.id).await?;
    Ok(TaskFormOptions::from(choices))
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
            DeleteTaskError::InUse => {
                AppError::Internal("an in-use delete has its own page".to_string())
            }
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
