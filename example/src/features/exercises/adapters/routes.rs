//! The exercises routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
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
use crate::features::exercises::usecases::exercise_form_choices::ExerciseFormChoices;
use crate::features::exercises::usecases::exercise_form_choices::exercise_form_choices;
use crate::features::exercises::usecases::find_exercise::find_exercise;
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

// The comment inside the router is where `spellbook new crud` and `endpoint` add their route
// lines. Keep it: cargo fmt leaves a comment on a line of its own, but joins a lone
// `Router::new().route(...)` into one line that has no place to insert after.
pub fn routes() -> Router<AppState> {
    Router::new()
        // routes
        .route("/exercises", get(show_exercises).post(add_exercise))
        .route(
            "/exercises/{id}",
            put(save_exercise).delete(remove_exercise),
        )
        .route("/exercises/{id}/edit", get(edit_exercise))
}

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
    let options = ExerciseFormOptions::from(exercise_form_choices(&user.id).await?);
    let new_row = ExerciseFormRow::to_add("/exercises", options);
    Ok(ExercisesIndexPage::new(layout, listing, new_row).into_response())
}

/// `POST /exercises`: htmx gets a blank form and the new row, in place of the form; a plain
/// form goes back to the list. A form that does not read, or breaks a rule, comes back with its
/// messages, `422`. A form hosted on another page of this site (its `return_to`, checked by
/// `htmx::local_path`) goes back to that page instead, and its next blank form keeps the
/// references just sent; any other `return_to` is ignored.
async fn add_exercise(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    hx: HxRequest,
    Form(form): Form<ExerciseForm>,
) -> Result<Response, AppError> {
    let options = ExerciseFormOptions::from(exercise_form_choices(&user.id).await?);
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
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/exercises")
        .to_string();
    let new_row = ExerciseFormRow::to_add("/exercises", options.clone()).after_adding(&form);
    match (created, hx) {
        (Ok(exercise), HxRequest::Htmx) => {
            let row = ExerciseRow { exercise, options };
            htmx::fragments([new_row.render(), row.render()])
        }
        (Ok(_), HxRequest::FullPage) => Ok(htmx::redirect(hx, &back_to)),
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
    let exercise = find_exercise(state.exercise_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = ExerciseFormOptions::from(exercise_form_choices(&user.id).await?);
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
    let options = ExerciseFormOptions::from(exercise_form_choices(&user.id).await?);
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

/// The use case's choices are the form's options: the same lists, field by field.
impl From<ExerciseFormChoices> for ExerciseFormOptions {
    fn from(choices: ExerciseFormChoices) -> ExerciseFormOptions {
        let ExerciseFormChoices {} = choices;
        ExerciseFormOptions {}
    }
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
