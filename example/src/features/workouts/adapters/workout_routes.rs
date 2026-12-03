//! The workout pages: the list, the new page, each workout's page, its edit page and the forms that change it.
//! Each handler calls one use case, never a repository.

use axum::Router;
use axum::extract::Form;
use axum::extract::Path;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::response::Redirect;
use axum::response::Response;
use axum::routing::get;
use axum::routing::post;
use serde::Deserialize;

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::workouts::adapters::pages::workout_edit::WorkoutEditPage;
use crate::features::workouts::adapters::pages::workout_new::WorkoutNewPage;
use crate::features::workouts::adapters::pages::workout_show::WorkoutProblem;
use crate::features::workouts::adapters::pages::workout_show::{WorkoutOptions, WorkoutShowPage};
use crate::features::workouts::adapters::pages::workouts_index::WorkoutsIndexPage;
use crate::features::workouts::domain::workout::*;
use crate::features::workouts::usecases::add_entry_workout::{
    AddEntryWorkoutError, AddEntryWorkoutInput, add_entry_workout,
};
use crate::features::workouts::usecases::create_workout::{
    CreateWorkoutError, CreateWorkoutInput, create_workout,
};
use crate::features::workouts::usecases::delete_workout::{DeleteWorkoutError, delete_workout};
use crate::features::workouts::usecases::find_workout::{FindWorkoutError, find_workout};
use crate::features::workouts::usecases::list_workouts::list_workouts;
use crate::features::workouts::usecases::log_set_workout::{
    LogSetWorkoutError, LogSetWorkoutInput, log_set_workout,
};
use crate::features::workouts::usecases::move_up_workout::{
    MoveUpWorkoutError, MoveUpWorkoutInput, move_up_workout,
};
use crate::features::workouts::usecases::remove_set_workout::{
    RemoveSetWorkoutError, RemoveSetWorkoutInput, remove_set_workout,
};
use crate::features::workouts::usecases::swap_entries_workout::{
    SwapEntriesWorkoutError, SwapEntriesWorkoutInput, swap_entries_workout,
};
use crate::features::workouts::usecases::update_workout::{
    UpdateWorkoutError, UpdateWorkoutInput, update_workout,
};
use crate::shared::aggregate_pages;
use crate::shared::error::AppError;
use crate::shared::form::{self, FieldErrors};
use crate::shared::layout::Layout;

#[cfg(test)]
#[path = "workout_routes_test.rs"]
mod tests;

/// The workout routes, which the feature's router merges.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/workouts", get(show_workouts).post(add_workout))
        .route("/workouts/new", get(new_workout))
        .route(
            "/workouts/{id}",
            get(show_workout).put(save_workout).delete(remove_workout),
        )
        .route("/workouts/{id}/edit", get(edit_workout))
        .route("/workouts/{id}/add_entry", post(send_add_entry))
        .route("/workouts/{id}/log_set", post(send_log_set))
        .route("/workouts/{id}/remove_set", post(send_remove_set))
        .route("/workouts/{id}/move_up", post(send_move_up))
        .route("/workouts/{id}/swap_entries", post(send_swap_entries))
}

/// `GET /workouts`: the person's workouts, newest first, each linking to its page.
async fn show_workouts(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let rows = list_workouts(&*state.workout_repo, &user.id).await?;
    Ok(WorkoutsIndexPage { layout, rows }.into_response())
}

/// `GET /workouts/{id}`: the workout's page; `404` when there is none, or it is another person's.
async fn show_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
) -> Result<Response, AppError> {
    let workout = find_workout(&*state.workout_repo, &user.id, &id).await?;
    let page = workout_page(&state, &user, layout, workout, None).await?;
    Ok(page.into_response())
}

/// The page of `workout`, with `problem` by the form it is about when a form was refused.
/// The one place the page is put together.
async fn workout_page(
    state: &AppState,
    user: &CurrentUser,
    layout: Layout,
    workout: Workout,
    problem: Option<WorkoutProblem>,
) -> Result<WorkoutShowPage, AppError> {
    let options = workout_options(state, user).await?;
    Ok(WorkoutShowPage {
        layout,
        workout,
        options,
        problem,
    })
}

/// The choices of each `<select>` on the pages, one list per reference to another root: the
/// person's own rows, or every row of a shared root.
#[allow(
    unused_variables,
    reason = "a root whose forms name no other root reads no list"
)]
async fn workout_options(state: &AppState, user: &CurrentUser) -> Result<WorkoutOptions, AppError> {
    Ok(WorkoutOptions {
        add_entry_exercise: choices(
            crate::features::exercises::usecases::list_exercises::list_exercises(
                &*state.exercise_repo,
                &user.id,
            )
            .await?,
            |row| row.id,
            crate::features::exercises::usecases::list_exercises::label,
        ),
    })
}

/// The options of a `<select>` over `rows`: each sends its id and shows its label.
#[allow(
    dead_code,
    reason = "a root whose forms name no other root has no select"
)]
fn choices<T, Id: std::fmt::Display>(
    rows: Vec<T>,
    id: impl Fn(&T) -> Id,
    label: impl Fn(&T) -> String,
) -> crate::shared::form::Choices {
    crate::shared::form::Choices::new(rows.iter().map(|row| (id(row), label(row))))
}

/// `GET /workouts/new`: the blank form that adds a workout; Cancel goes back to the list.
async fn new_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let options = workout_options(&state, &user).await?;
    let page = WorkoutNewPage {
        layout,
        form: CreateWorkoutForm::default(),
        problem: WorkoutProblem::default(),
        options,
    };
    Ok(page.into_response())
}

/// `POST /workouts`: makes the workout and goes to its page (`303`). A form that does
/// not read, names a row that is not the person's, or that the workout refuses comes back as
/// the new page with its values and the messages, `422`.
async fn add_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Form(form): Form<CreateWorkoutForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => WorkoutProblem::invalid("create", errors),
        Ok(input) => match create_workout(&*state.workout_repo, &user.id, input).await {
            Ok(id) => return Ok(Redirect::to(&format!("/workouts/{id}")).into_response()),
            Err(CreateWorkoutError::NotYours { field }) => {
                WorkoutProblem::not_yours("create", field)
            }
            Err(CreateWorkoutError::Repo(error)) => return Err(error.into()),
        },
    };
    let options = workout_options(&state, &user).await?;
    let page = WorkoutNewPage {
        layout,
        form,
        problem,
        options,
    };
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// The new page's form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CreateWorkoutForm {
    pub performed_on: String,
}

impl CreateWorkoutForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<CreateWorkoutInput, FieldErrors> {
        let problems =
            FieldErrors::from_problems([("performed_on", form::date(&self.performed_on).err())]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<CreateWorkoutInput> {
        Some(CreateWorkoutInput {
            performed_on: form::date(&self.performed_on).ok()?,
        })
    }
}

/// `GET /workouts/{id}/edit`: the form filled in; Cancel goes back to the workout's page.
/// `404` when there is none, or it is another person's.
async fn edit_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
) -> Result<Response, AppError> {
    let workout = find_workout(&*state.workout_repo, &user.id, &id).await?;
    let options = workout_options(&state, &user).await?;
    let page = WorkoutEditPage {
        layout,
        id,
        form: UpdateWorkoutForm::from(&workout),
        problem: WorkoutProblem::default(),
        options,
    };
    Ok(page.into_response())
}

/// `PUT /workouts/{id}`, sent by htmx from the edit page: saves the changes and answers `200`
/// with `HX-Redirect` to the workout's page. A form that does not read, names a row that is not
/// the person's, or that the workout refuses comes back as the edit page, `422`; `404` when
/// there is none, or it is another person's.
async fn save_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
    Form(form): Form<UpdateWorkoutForm>,
) -> Result<Response, AppError> {
    // Another person's id, or a missing one, is 404 before the form is read.
    find_workout(&*state.workout_repo, &user.id, &id).await?;
    let problem = match form.input() {
        Err(errors) => WorkoutProblem::invalid("update", errors),
        Ok(input) => match update_workout(&*state.workout_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(aggregate_pages::navigate_to(&format!("/workouts/{id}"))),
            Err(UpdateWorkoutError::NotFound) => return Err(AppError::NotFound),
            Err(UpdateWorkoutError::NotYours { field }) => {
                WorkoutProblem::not_yours("update", field)
            }
            Err(UpdateWorkoutError::Repo(error)) => return Err(error.into()),
        },
    };
    let options = workout_options(&state, &user).await?;
    let page = WorkoutEditPage {
        layout,
        id,
        form,
        problem,
        options,
    };
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// The edit page's form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UpdateWorkoutForm {
    pub performed_on: String,
}

impl UpdateWorkoutForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<UpdateWorkoutInput, FieldErrors> {
        let problems =
            FieldErrors::from_problems([("performed_on", form::date(&self.performed_on).err())]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<UpdateWorkoutInput> {
        Some(UpdateWorkoutInput {
            performed_on: form::date(&self.performed_on).ok()?,
        })
    }
}

impl From<&Workout> for UpdateWorkoutForm {
    /// The form filled in with the stored workout: where editing starts.
    fn from(workout: &Workout) -> UpdateWorkoutForm {
        UpdateWorkoutForm {
            performed_on: form::shown(&workout.performed_on),
        }
    }
}

/// `DELETE /workouts/{id}`, sent by htmx from the workout's page: removes it and answers
/// `200` with `HX-Redirect` to the list. One that other rows still point at stays, and its page
/// comes back with the reason, `409`; `404` when there is none, or it is another person's.
async fn remove_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
) -> Result<Response, AppError> {
    match delete_workout(&*state.workout_repo, &user.id, &id).await {
        Ok(()) => Ok(aggregate_pages::navigate_to("/workouts")),
        Err(DeleteWorkoutError::NotFound) => Err(AppError::NotFound),
        Err(DeleteWorkoutError::InUse(_)) => {
            let workout = find_workout(&*state.workout_repo, &user.id, &id).await?;
            let problem = WorkoutProblem::in_use();
            let page = workout_page(&state, &user, layout, workout, Some(problem)).await?;
            Ok((StatusCode::CONFLICT, page).into_response())
        }
        Err(DeleteWorkoutError::Repo(error)) => Err(error.into()),
    }
}

/// `POST /workouts/{id}/add_entry`: calls `add_entry` on the workout and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// workout refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_add_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
    Form(form): Form<AddEntryWorkoutForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => WorkoutProblem::invalid("add_entry", errors),
        Ok(input) => match add_entry_workout(&*state.workout_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(Redirect::to(&format!("/workouts/{id}")).into_response()),
            Err(AddEntryWorkoutError::NotFound) => return Err(AppError::NotFound),
            Err(AddEntryWorkoutError::NotYours { field }) => {
                WorkoutProblem::not_yours("add_entry", field)
            }
            Err(AddEntryWorkoutError::Repo(error)) => return Err(error.into()),
        },
    };
    let workout = find_workout(&*state.workout_repo, &user.id, &id).await?;
    let page = workout_page(&state, &user, layout, workout, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// The `add_entry` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AddEntryWorkoutForm {
    pub exercise: String,
}

impl AddEntryWorkoutForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<AddEntryWorkoutInput, FieldErrors> {
        let problems = FieldErrors::from_problems([(
            "exercise",
            form::id::<crate::features::exercises::domain::exercise::ExerciseId>(&self.exercise)
                .err(),
        )]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<AddEntryWorkoutInput> {
        Some(AddEntryWorkoutInput {
            exercise: form::id::<crate::features::exercises::domain::exercise::ExerciseId>(
                &self.exercise,
            )
            .ok()?,
        })
    }
}

/// `POST /workouts/{id}/log_set`: calls `log_set` on the workout and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// workout refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_log_set(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
    Form(form): Form<LogSetWorkoutForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => WorkoutProblem::invalid("log_set", errors),
        Ok(input) => match log_set_workout(&*state.workout_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(Redirect::to(&format!("/workouts/{id}")).into_response()),
            Err(LogSetWorkoutError::NotFound) => return Err(AppError::NotFound),
            Err(LogSetWorkoutError::NotYours { field }) => {
                WorkoutProblem::not_yours("log_set", field)
            }
            Err(LogSetWorkoutError::Refused(refused)) => {
                WorkoutProblem::refused("log_set", log_set_refusal_text(&refused))
            }
            Err(LogSetWorkoutError::Repo(error)) => return Err(error.into()),
        },
    };
    let workout = find_workout(&*state.workout_repo, &user.id, &id).await?;
    let page = workout_page(&state, &user, layout, workout, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// What the workout said when it refused, as a sentence the page shows by the form.
fn log_set_refusal_text(error: &WorkoutError) -> String {
    match error {
        WorkoutError::NoSuchEntry => "No such entry.",
        WorkoutError::NoSuchSet => "No such set.",
        WorkoutError::BadReps => "Bad reps.",
        WorkoutError::CannotMove => "Cannot move.",
    }
    .to_string()
}

/// The `log_set` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct LogSetWorkoutForm {
    pub entry: String,
    pub reps: String,
    pub weight: String,
}

impl LogSetWorkoutForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<LogSetWorkoutInput, FieldErrors> {
        let problems = FieldErrors::from_problems([
            ("entry", form::id::<EntryId>(&self.entry).err()),
            ("reps", aggregate_pages::number::<i64>(&self.reps).err()),
            ("weight", aggregate_pages::number::<f64>(&self.weight).err()),
        ]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<LogSetWorkoutInput> {
        Some(LogSetWorkoutInput {
            entry: form::id::<EntryId>(&self.entry).ok()?,
            reps: aggregate_pages::number::<i64>(&self.reps).ok()?,
            weight: aggregate_pages::number::<f64>(&self.weight).ok()?,
        })
    }
}

/// `POST /workouts/{id}/remove_set`: calls `remove_set` on the workout and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// workout refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_remove_set(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
    Form(form): Form<RemoveSetWorkoutForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => WorkoutProblem::invalid("remove_set", errors),
        Ok(input) => match remove_set_workout(&*state.workout_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(Redirect::to(&format!("/workouts/{id}")).into_response()),
            Err(RemoveSetWorkoutError::NotFound) => return Err(AppError::NotFound),
            Err(RemoveSetWorkoutError::NotYours { field }) => {
                WorkoutProblem::not_yours("remove_set", field)
            }
            Err(RemoveSetWorkoutError::Refused(refused)) => {
                WorkoutProblem::refused("remove_set", remove_set_refusal_text(&refused))
            }
            Err(RemoveSetWorkoutError::Repo(error)) => return Err(error.into()),
        },
    };
    let workout = find_workout(&*state.workout_repo, &user.id, &id).await?;
    let page = workout_page(&state, &user, layout, workout, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// What the workout said when it refused, as a sentence the page shows by the form.
fn remove_set_refusal_text(error: &WorkoutError) -> String {
    match error {
        WorkoutError::NoSuchEntry => "No such entry.",
        WorkoutError::NoSuchSet => "No such set.",
        WorkoutError::BadReps => "Bad reps.",
        WorkoutError::CannotMove => "Cannot move.",
    }
    .to_string()
}

/// The `remove_set` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RemoveSetWorkoutForm {
    pub entry: String,
    pub set: String,
}

impl RemoveSetWorkoutForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<RemoveSetWorkoutInput, FieldErrors> {
        let problems = FieldErrors::from_problems([
            ("entry", form::id::<EntryId>(&self.entry).err()),
            ("set", form::id::<SetId>(&self.set).err()),
        ]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<RemoveSetWorkoutInput> {
        Some(RemoveSetWorkoutInput {
            entry: form::id::<EntryId>(&self.entry).ok()?,
            set: form::id::<SetId>(&self.set).ok()?,
        })
    }
}

/// `POST /workouts/{id}/move_up`: calls `move_up` on the workout and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// workout refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_move_up(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
    Form(form): Form<MoveUpWorkoutForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => WorkoutProblem::invalid("move_up", errors),
        Ok(input) => match move_up_workout(&*state.workout_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(Redirect::to(&format!("/workouts/{id}")).into_response()),
            Err(MoveUpWorkoutError::NotFound) => return Err(AppError::NotFound),
            Err(MoveUpWorkoutError::NotYours { field }) => {
                WorkoutProblem::not_yours("move_up", field)
            }
            Err(MoveUpWorkoutError::Refused(refused)) => {
                WorkoutProblem::refused("move_up", move_up_refusal_text(&refused))
            }
            Err(MoveUpWorkoutError::Repo(error)) => return Err(error.into()),
        },
    };
    let workout = find_workout(&*state.workout_repo, &user.id, &id).await?;
    let page = workout_page(&state, &user, layout, workout, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// What the workout said when it refused, as a sentence the page shows by the form.
fn move_up_refusal_text(error: &WorkoutError) -> String {
    match error {
        WorkoutError::NoSuchEntry => "No such entry.",
        WorkoutError::NoSuchSet => "No such set.",
        WorkoutError::BadReps => "Bad reps.",
        WorkoutError::CannotMove => "Cannot move.",
    }
    .to_string()
}

/// The `move_up` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct MoveUpWorkoutForm {
    pub entry: String,
}

impl MoveUpWorkoutForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<MoveUpWorkoutInput, FieldErrors> {
        let problems = FieldErrors::from_problems([(
            "entry",
            aggregate_pages::number::<usize>(&self.entry).err(),
        )]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<MoveUpWorkoutInput> {
        Some(MoveUpWorkoutInput {
            entry: aggregate_pages::number::<usize>(&self.entry).ok()?,
        })
    }
}

/// `POST /workouts/{id}/swap_entries`: calls `swap_entries` on the workout and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// workout refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_swap_entries(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
    Form(form): Form<SwapEntriesWorkoutForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => WorkoutProblem::invalid("swap_entries", errors),
        Ok(input) => match swap_entries_workout(&*state.workout_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(Redirect::to(&format!("/workouts/{id}")).into_response()),
            Err(SwapEntriesWorkoutError::NotFound) => return Err(AppError::NotFound),
            Err(SwapEntriesWorkoutError::NotYours { field }) => {
                WorkoutProblem::not_yours("swap_entries", field)
            }
            Err(SwapEntriesWorkoutError::Refused(refused)) => {
                WorkoutProblem::refused("swap_entries", swap_entries_refusal_text(&refused))
            }
            Err(SwapEntriesWorkoutError::Repo(error)) => return Err(error.into()),
        },
    };
    let workout = find_workout(&*state.workout_repo, &user.id, &id).await?;
    let page = workout_page(&state, &user, layout, workout, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// What the workout said when it refused, as a sentence the page shows by the form.
fn swap_entries_refusal_text(error: &WorkoutError) -> String {
    match error {
        WorkoutError::NoSuchEntry => "No such entry.",
        WorkoutError::NoSuchSet => "No such set.",
        WorkoutError::BadReps => "Bad reps.",
        WorkoutError::CannotMove => "Cannot move.",
    }
    .to_string()
}

/// The `swap_entries` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SwapEntriesWorkoutForm {
    pub first: String,
    pub second: String,
}

impl SwapEntriesWorkoutForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<SwapEntriesWorkoutInput, FieldErrors> {
        let problems = FieldErrors::from_problems([
            ("first", aggregate_pages::number::<usize>(&self.first).err()),
            (
                "second",
                aggregate_pages::number::<usize>(&self.second).err(),
            ),
        ]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<SwapEntriesWorkoutInput> {
        Some(SwapEntriesWorkoutInput {
            first: aggregate_pages::number::<usize>(&self.first).ok()?,
            second: aggregate_pages::number::<usize>(&self.second).ok()?,
        })
    }
}

impl From<FindWorkoutError> for AppError {
    fn from(error: FindWorkoutError) -> AppError {
        match error {
            FindWorkoutError::NotFound => AppError::NotFound,
            FindWorkoutError::Repo(error) => error.into(),
        }
    }
}
