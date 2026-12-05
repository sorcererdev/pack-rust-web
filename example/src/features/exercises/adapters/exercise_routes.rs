//! The exercise pages: the list, the new page, each exercise's page, its edit page and the forms that change it.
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
use serde::Deserialize;

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::exercises::adapters::pages::exercise_edit::ExerciseEditPage;
use crate::features::exercises::adapters::pages::exercise_new::ExerciseNewPage;
use crate::features::exercises::adapters::pages::exercise_show::ExerciseProblem;
use crate::features::exercises::adapters::pages::exercise_show::{
    ExerciseOptions, ExerciseShowPage,
};
use crate::features::exercises::adapters::pages::exercises_index::ExercisesIndexPage;
use crate::features::exercises::domain::exercise::*;
use crate::features::exercises::service::create_exercise::{
    CreateExerciseError, CreateExerciseInput, create_exercise,
};
use crate::features::exercises::service::delete_exercise::{DeleteExerciseError, delete_exercise};
use crate::features::exercises::service::find_exercise::{FindExerciseError, find_exercise};
use crate::features::exercises::service::list_exercises::list_exercises;
use crate::features::exercises::service::update_exercise::{
    UpdateExerciseError, UpdateExerciseInput, update_exercise,
};
use crate::shared::aggregate_pages;
use crate::shared::error::AppError;
use crate::shared::form::{self, FieldErrors};
use crate::shared::layout::Layout;

#[cfg(test)]
#[path = "exercise_routes_test.rs"]
mod tests;

/// The exercise routes, which the feature's router merges.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/exercises", get(show_exercises).post(add_exercise))
        .route("/exercises/new", get(new_exercise))
        .route(
            "/exercises/{id}",
            get(show_exercise)
                .put(save_exercise)
                .delete(remove_exercise),
        )
        .route("/exercises/{id}/edit", get(edit_exercise))
}

/// `GET /exercises`: every exercise, newest first, each linking to its page.
async fn show_exercises(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let rows = list_exercises(&*state.exercise_repo, &user.id).await?;
    Ok(ExercisesIndexPage { layout, rows }.into_response())
}

/// `GET /exercises/{id}`: the exercise's page; `404` when there is none.
async fn show_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ExerciseId>,
) -> Result<Response, AppError> {
    let exercise = find_exercise(&*state.exercise_repo, &user.id, &id).await?;
    let page = exercise_page(&state, &user, layout, exercise, None).await?;
    Ok(page.into_response())
}

/// The page of `exercise`, with `problem` by the form it is about when a form was refused.
/// The one place the page is put together.
async fn exercise_page(
    state: &AppState,
    user: &CurrentUser,
    layout: Layout,
    exercise: Exercise,
    problem: Option<ExerciseProblem>,
) -> Result<ExerciseShowPage, AppError> {
    let options = exercise_options(state, user).await?;
    Ok(ExerciseShowPage {
        layout,
        exercise,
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
async fn exercise_options(
    state: &AppState,
    user: &CurrentUser,
) -> Result<ExerciseOptions, AppError> {
    Ok(ExerciseOptions {})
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

/// `GET /exercises/new`: the blank form that adds a exercise; Cancel goes back to the list.
async fn new_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let options = exercise_options(&state, &user).await?;
    let page = ExerciseNewPage {
        layout,
        form: CreateExerciseForm::default(),
        problem: ExerciseProblem::default(),
        options,
    };
    Ok(page.into_response())
}

/// `POST /exercises`: makes the exercise and goes to its page (`303`). A form that does
/// not read, names a row that is not the person's, or that the exercise refuses comes back as
/// the new page with its values and the messages, `422`.
async fn add_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Form(form): Form<CreateExerciseForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => ExerciseProblem::invalid("create", errors),
        Ok(input) => match create_exercise(&*state.exercise_repo, &user.id, input).await {
            Ok(id) => return Ok(Redirect::to(&format!("/exercises/{id}")).into_response()),
            Err(CreateExerciseError::NotYours { field }) => {
                ExerciseProblem::not_yours("create", field)
            }
            Err(CreateExerciseError::Repo(error)) => return Err(error.into()),
        },
    };
    let options = exercise_options(&state, &user).await?;
    let page = ExerciseNewPage {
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
pub struct CreateExerciseForm {
    pub name: String,
    pub added_on: String,
}

impl CreateExerciseForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<CreateExerciseInput, FieldErrors> {
        let problems = FieldErrors::from_problems([
            ("name", form::text(&self.name).err()),
            ("added_on", form::date(&self.added_on).err()),
        ]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<CreateExerciseInput> {
        Some(CreateExerciseInput {
            name: form::text(&self.name).ok()?,
            added_on: form::date(&self.added_on).ok()?,
        })
    }
}

/// `GET /exercises/{id}/edit`: the form filled in; Cancel goes back to the exercise's page.
/// `404` when there is none.
async fn edit_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ExerciseId>,
) -> Result<Response, AppError> {
    let exercise = find_exercise(&*state.exercise_repo, &user.id, &id).await?;
    let options = exercise_options(&state, &user).await?;
    let page = ExerciseEditPage {
        layout,
        id,
        form: UpdateExerciseForm::from(&exercise),
        problem: ExerciseProblem::default(),
        options,
    };
    Ok(page.into_response())
}

/// `PUT /exercises/{id}`, sent by htmx from the edit page: saves the changes and answers `200`
/// with `HX-Redirect` to the exercise's page. A form that does not read, names a row that is not
/// the person's, or that the exercise refuses comes back as the edit page, `422`; `404` when
/// there is none.
async fn save_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ExerciseId>,
    Form(form): Form<UpdateExerciseForm>,
) -> Result<Response, AppError> {
    // Another person's id, or a missing one, is 404 before the form is read.
    find_exercise(&*state.exercise_repo, &user.id, &id).await?;
    let problem = match form.input() {
        Err(errors) => ExerciseProblem::invalid("update", errors),
        Ok(input) => match update_exercise(&*state.exercise_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(aggregate_pages::navigate_to(&format!("/exercises/{id}"))),
            Err(UpdateExerciseError::NotFound) => return Err(AppError::NotFound),
            Err(UpdateExerciseError::NotYours { field }) => {
                ExerciseProblem::not_yours("update", field)
            }
            Err(UpdateExerciseError::Repo(error)) => return Err(error.into()),
        },
    };
    let options = exercise_options(&state, &user).await?;
    let page = ExerciseEditPage {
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
pub struct UpdateExerciseForm {
    pub name: String,
    pub added_on: String,
}

impl UpdateExerciseForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<UpdateExerciseInput, FieldErrors> {
        let problems = FieldErrors::from_problems([
            ("name", form::text(&self.name).err()),
            ("added_on", form::date(&self.added_on).err()),
        ]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<UpdateExerciseInput> {
        Some(UpdateExerciseInput {
            name: form::text(&self.name).ok()?,
            added_on: form::date(&self.added_on).ok()?,
        })
    }
}

impl From<&Exercise> for UpdateExerciseForm {
    /// The form filled in with the stored exercise: where editing starts.
    fn from(exercise: &Exercise) -> UpdateExerciseForm {
        UpdateExerciseForm {
            name: form::shown(&exercise.name),
            added_on: form::shown(&exercise.added_on),
        }
    }
}

/// `DELETE /exercises/{id}`, sent by htmx from the exercise's page: removes it and answers
/// `200` with `HX-Redirect` to the list. One that other rows still point at stays, and its page
/// comes back with the reason, `409`; `404` when there is none.
async fn remove_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ExerciseId>,
) -> Result<Response, AppError> {
    match delete_exercise(&*state.exercise_repo, &user.id, &id).await {
        Ok(()) => Ok(aggregate_pages::navigate_to("/exercises")),
        Err(DeleteExerciseError::NotFound) => Err(AppError::NotFound),
        Err(DeleteExerciseError::InUse(_)) => {
            let exercise = find_exercise(&*state.exercise_repo, &user.id, &id).await?;
            let problem = ExerciseProblem::in_use();
            let page = exercise_page(&state, &user, layout, exercise, Some(problem)).await?;
            Ok((StatusCode::CONFLICT, page).into_response())
        }
        Err(DeleteExerciseError::Repo(error)) => Err(error.into()),
    }
}

impl From<FindExerciseError> for AppError {
    fn from(error: FindExerciseError) -> AppError {
        match error {
            FindExerciseError::NotFound => AppError::NotFound,
            FindExerciseError::Repo(error) => error.into(),
        }
    }
}
