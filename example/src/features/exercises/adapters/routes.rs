//! The exercises routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::adapters::components::exercise_form::ExerciseForm;
use crate::features::exercises::adapters::components::exercise_form::ExerciseFormOptions;
use crate::features::exercises::adapters::components::exercise_form::ExerciseFormRow;
use crate::features::exercises::adapters::components::exercise_row::ExerciseRow;
use crate::features::exercises::adapters::pages::exercises_index::ExercisesIndexPage;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::domain::exercise::ExerciseInput;
use crate::features::exercises::usecases::create_exercise::CreateExerciseError;
use crate::features::exercises::usecases::create_exercise::create_exercise;
use crate::features::exercises::usecases::delete_exercise::DeleteExerciseError;
use crate::features::exercises::usecases::delete_exercise::delete_exercise;
use crate::features::exercises::usecases::list_exercises::ListExercisesError;
use crate::features::exercises::usecases::list_exercises::list_exercises;
use crate::features::exercises::usecases::update_exercise::UpdateExerciseError;
use crate::features::exercises::usecases::update_exercise::update_exercise;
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

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/exercises", get(show_exercises).post(add_exercise))
        .route(
            "/exercises/{id}",
            put(save_exercise).delete(remove_exercise),
        )
        .route("/exercises/{id}/edit", get(edit_exercise))
}

/// How many of a person's rows each `<select>` of the exercise form offers, newest
/// first.
pub const EXERCISE_CHOICES: u32 = 500;

/// `GET /exercises`: the person's exercises, newest first, a page at a time
/// (`?page=2`), under the form that adds one.
async fn show_exercises(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing =
        list_exercises(state.exercise_repo.as_ref(), &user.id, query.page_number()).await?;
    let options = exercise_form_options(&state, &user.id).await?;
    let new_row = ExerciseFormRow::to_add("/exercises", options);
    Ok(ExercisesIndexPage::new(layout, listing, new_row).into_response())
}

/// `POST /exercises`: htmx gets a blank form and the new row, in place of the form; a plain
/// form goes back to the list. A form that does not read, or breaks a rule, comes back with its
/// messages, `422`.
async fn add_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    hx: HxRequest,
    Form(form): Form<ExerciseForm>,
) -> Result<Response, AppError> {
    let options = exercise_form_options(&state, &user.id).await?;
    let created = match ExerciseInput::try_from(form.clone()) {
        Ok(input) => {
            create_exercise(
                state.exercise_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                input,
            )
            .await
        }
        Err(errors) => Err(CreateExerciseError::Invalid(errors)),
    };
    let new_row = ExerciseFormRow::to_add("/exercises", options.clone());
    match (created, hx) {
        (Ok(exercise), HxRequest::Htmx) => {
            let row = ExerciseRow { exercise, options };
            htmx::fragments([new_row.render(), row.render()])
        }
        (Ok(_), HxRequest::FullPage) => Ok(htmx::redirect(hx, "/exercises")),
        (Err(CreateExerciseError::Invalid(errors)), HxRequest::Htmx) => {
            let new_row = ExerciseFormRow {
                form,
                errors,
                ..new_row
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, new_row).into_response())
        }
        (Err(CreateExerciseError::Invalid(errors)), HxRequest::FullPage) => {
            let listing =
                list_exercises(state.exercise_repo.as_ref(), &user.id, PageNumber::first()).await?;
            let new_row = ExerciseFormRow {
                form,
                errors,
                ..new_row
            };
            let page = ExercisesIndexPage::new(layout, listing, new_row);
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        (Err(error), _) => Err(error.into()),
    }
}

/// `GET /exercises/{id}/edit`: the row as a form, filled in; `404` when it is not one of the
/// person's.
async fn edit_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<ExerciseId>,
) -> Result<Response, AppError> {
    // A read to fill the form in, like the choices: there is no rule to apply, so no use case.
    let exercise = state
        .exercise_repo
        .get(&user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = exercise_form_options(&state, &user.id).await?;
    let form = ExerciseForm::from(&exercise);
    let row = ExerciseFormRow::to_edit(id, form, &format!("/exercises/{id}"), options);
    Ok(row.into_response())
}

/// `PUT /exercises/{id}`: the changed row, or the form again with its messages, `422`; `404`
/// when it is not one of the person's.
async fn save_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<ExerciseId>,
    Form(form): Form<ExerciseForm>,
) -> Result<Response, AppError> {
    let options = exercise_form_options(&state, &user.id).await?;
    let updated = match ExerciseInput::try_from(form.clone()) {
        Ok(input) => {
            update_exercise(
                state.exercise_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                id,
                input,
            )
            .await
        }
        Err(errors) => Err(UpdateExerciseError::Invalid(errors)),
    };
    match updated {
        Ok(exercise) => Ok(ExerciseRow { exercise, options }.into_response()),
        Err(UpdateExerciseError::Invalid(errors)) => {
            let action = format!("/exercises/{id}");
            let row = ExerciseFormRow {
                errors,
                ..ExerciseFormRow::to_edit(id, form, &action, options)
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, row).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /exercises/{id}`: `200` and nothing, which htmx's `delete` swap takes as the sign
/// to remove the row (it would swap nothing for a `204`); `404` when it is not one of the
/// person's.
async fn remove_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<ExerciseId>,
) -> Result<Response, AppError> {
    delete_exercise(state.exercise_repo.as_ref(), &user.id, id).await?;
    Ok(StatusCode::OK.into_response())
}

/// The choices of the exercise form's `<select>`s: the person's own rows, at most
/// `EXERCISE_CHOICES` of each, newest first, each named by its `label()`.
#[allow(
    unused_variables,
    reason = "a model without references has no choices to read"
)]
async fn exercise_form_options(
    state: &AppState,
    user: &UserId,
) -> Result<ExerciseFormOptions, AppError> {
    Ok(ExerciseFormOptions {})
}

impl From<ListExercisesError> for AppError {
    fn from(error: ListExercisesError) -> AppError {
        match error {
            ListExercisesError::Repo(error) => error.into(),
        }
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

impl From<UpdateExerciseError> for AppError {
    fn from(error: UpdateExerciseError) -> AppError {
        match error {
            UpdateExerciseError::NotFound => AppError::NotFound,
            UpdateExerciseError::Invalid(errors) => AppError::Invalid(errors),
            UpdateExerciseError::Repo(error) => error.into(),
        }
    }
}

impl From<DeleteExerciseError> for AppError {
    fn from(error: DeleteExerciseError) -> AppError {
        match error {
            DeleteExerciseError::NotFound => AppError::NotFound,
            DeleteExerciseError::Repo(error) => error.into(),
        }
    }
}
