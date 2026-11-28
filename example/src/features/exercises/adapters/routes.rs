//! The exercises routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::exercises::adapters::components::exercise_row::ExerciseRow;
use crate::features::exercises::adapters::pages::exercises_index::ExercisesIndexPage;
use crate::features::exercises::usecases::create_exercise::{
    CreateExerciseError, CreateExerciseInput, create_exercise,
};
use crate::features::exercises::usecases::list_exercises::{ListExercisesInput, list_exercises};
use crate::shared::error::AppError;
use crate::shared::form::FieldErrors;
use crate::shared::htmx::{self, HxRequest};
use crate::shared::layout::Layout;
use axum::Router;
use axum::extract::{Form, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::routing::post;
use serde::Deserialize;

// The tests sit here, not at the end: `spellbook new endpoint` adds each handler at the end.
#[cfg(test)]
#[path = "routes_test.rs"]
mod tests;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/exercises", post(add_exercise))
        .route("/exercises", get(show_exercises))
}

/// `GET /exercises`.
async fn show_exercises(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let exercises = list_exercises(
        state.exercise_repo.as_ref(),
        &user.id,
        ListExercisesInput {},
    )
    .await
    .map_err(|error| AppError::Internal(error.to_string()))?;
    let page = ExercisesIndexPage {
        layout,
        exercises,
        name: String::new(),
        errors: FieldErrors::default(),
    };
    Ok(page.into_response())
}

/// The add form's one field.
#[derive(Debug, Deserialize)]
struct ExerciseForm {
    name: String,
}

/// `POST /exercises`: htmx gets the new row (the form's target appends it to the table); a plain
/// form goes back to the list. A bad name comes back with its message, `422`.
async fn add_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    hx: HxRequest,
    Form(form): Form<ExerciseForm>,
) -> Result<Response, AppError> {
    let input = CreateExerciseInput {
        name: form.name.clone(),
    };
    let created = create_exercise(
        state.exercise_repo.as_ref(),
        &user.id,
        input,
        state.clock.as_ref(),
    )
    .await;
    match (created, hx) {
        (Ok(exercise), HxRequest::Htmx) => Ok(ExerciseRow { exercise }.into_response()),
        (Ok(_), HxRequest::FullPage) => Ok(htmx::redirect(hx, "/exercises")),
        (Err(CreateExerciseError::Invalid(errors)), _) => {
            let exercises = list_exercises(
                state.exercise_repo.as_ref(),
                &user.id,
                ListExercisesInput {},
            )
            .await
            .map_err(|error| AppError::Internal(error.to_string()))?;
            let page = ExercisesIndexPage {
                layout,
                exercises,
                name: form.name,
                errors,
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        (Err(error), _) => Err(error.into()),
    }
}

impl From<CreateExerciseError> for AppError {
    fn from(error: CreateExerciseError) -> AppError {
        match error {
            CreateExerciseError::Invalid(errors) => AppError::Invalid(errors),
            CreateExerciseError::Repo(error) => error.into(),
        }
    }
}
