//! The workouts routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::workouts::adapters::components::set_form::SetForm;
use crate::features::workouts::adapters::components::set_form::SetFormOptions;
use crate::features::workouts::adapters::components::set_form::SetFormRow;
use crate::features::workouts::adapters::components::set_row::SetRow;
use crate::features::workouts::adapters::components::workout_form::WorkoutForm;
use crate::features::workouts::adapters::components::workout_form::WorkoutFormOptions;
use crate::features::workouts::adapters::components::workout_form::WorkoutFormRow;
use crate::features::workouts::adapters::components::workout_row::WorkoutRow;
use crate::features::workouts::adapters::pages::sets_index::SetsIndexPage;
use crate::features::workouts::adapters::pages::workout_show::{self, WorkoutShowPage};
use crate::features::workouts::adapters::pages::workouts_index::WorkoutsIndexPage;
use crate::features::workouts::domain::set::SetId;
use crate::features::workouts::domain::set::SetInput;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::domain::workout::WorkoutInput;
use crate::features::workouts::usecases::create_set::CreateSetError;
use crate::features::workouts::usecases::create_set::create_set;
use crate::features::workouts::usecases::create_workout::CreateWorkoutError;
use crate::features::workouts::usecases::create_workout::create_workout;
use crate::features::workouts::usecases::delete_set::DeleteSetError;
use crate::features::workouts::usecases::delete_set::delete_set;
use crate::features::workouts::usecases::delete_workout::DeleteWorkoutError;
use crate::features::workouts::usecases::delete_workout::delete_workout;
use crate::features::workouts::usecases::find_set::find_set;
use crate::features::workouts::usecases::find_workout::find_workout;
use crate::features::workouts::usecases::get_workout::{
    GetWorkoutError, GetWorkoutInput, get_workout,
};
use crate::features::workouts::usecases::list_sets::ListSetsError;
use crate::features::workouts::usecases::list_sets::list_sets;
use crate::features::workouts::usecases::list_workouts::ListWorkoutsError;
use crate::features::workouts::usecases::list_workouts::list_workouts;
use crate::features::workouts::usecases::set_form_choices::SetFormChoices;
use crate::features::workouts::usecases::set_form_choices::set_form_choices;
use crate::features::workouts::usecases::update_set::UpdateSetError;
use crate::features::workouts::usecases::update_set::update_set;
use crate::features::workouts::usecases::update_workout::UpdateWorkoutError;
use crate::features::workouts::usecases::update_workout::update_workout;
use crate::features::workouts::usecases::workout_form_choices::WorkoutFormChoices;
use crate::features::workouts::usecases::workout_form_choices::workout_form_choices;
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
        .route("/sets", get(show_sets).post(add_set))
        .route("/sets/{id}", put(save_set).delete(remove_set))
        .route("/sets/{id}/edit", get(edit_set))
        .route("/workouts/{id}", get(show_workout))
        .route("/workouts", get(show_workouts).post(add_workout))
        .route("/workouts/{id}", put(save_workout).delete(remove_workout))
        .route("/workouts/{id}/edit", get(edit_workout))
}

/// `GET /workouts`: the person's workouts, newest first, a page at a time
/// (`?page=2`), under the form that adds one.
async fn show_workouts(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing = list_workouts(state.workout_repo.as_ref(), &user.id, query.page_number()).await?;
    let options = WorkoutFormOptions::from(workout_form_choices(&user.id).await?);
    let new_row = WorkoutFormRow::to_add("/workouts", options);
    Ok(WorkoutsIndexPage::new(layout, listing, new_row).into_response())
}

/// `POST /workouts`: htmx gets a blank form and the new row, in place of the form; a plain
/// form goes back to the list. A form that does not read, or breaks a rule, comes back with its
/// messages, `422`. A form hosted on another page of this site (its `return_to`, checked by
/// `htmx::local_path`) goes back to that page instead, and its next blank form keeps the
/// references just sent; any other `return_to` is ignored.
async fn add_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    hx: HxRequest,
    Form(form): Form<WorkoutForm>,
) -> Result<Response, AppError> {
    let options = WorkoutFormOptions::from(workout_form_choices(&user.id).await?);
    let created = match WorkoutInput::try_from(form.clone()) {
        Ok(input) => {
            create_workout(
                state.workout_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                input,
            )
            .await
        }
        Err(errors) => Err(CreateWorkoutError::Invalid(errors)),
    };
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/workouts")
        .to_string();
    let new_row = WorkoutFormRow::to_add("/workouts", options.clone()).after_adding(&form);
    match (created, hx) {
        (Ok(workout), HxRequest::Htmx) => {
            let row = WorkoutRow { workout, options };
            htmx::fragments([new_row.render(), row.render()])
        }
        (Ok(_), HxRequest::FullPage) => Ok(htmx::redirect(hx, &back_to)),
        (Err(CreateWorkoutError::Invalid(errors)), HxRequest::Htmx) => {
            let new_row = WorkoutFormRow {
                form,
                errors,
                ..new_row
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, new_row).into_response())
        }
        (Err(CreateWorkoutError::Invalid(errors)), HxRequest::FullPage) => {
            let listing =
                list_workouts(state.workout_repo.as_ref(), &user.id, PageNumber::first()).await?;
            let new_row = WorkoutFormRow {
                form,
                errors,
                ..new_row
            };
            let page = WorkoutsIndexPage::new(layout, listing, new_row);
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        (Err(error), _) => Err(error.into()),
    }
}

/// `GET /workouts/{id}/edit`: the row as a form, filled in; `404` when it is not one of the
/// person's.
async fn edit_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<WorkoutId>,
) -> Result<Response, AppError> {
    let workout = find_workout(state.workout_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = WorkoutFormOptions::from(workout_form_choices(&user.id).await?);
    let form = WorkoutForm::from(&workout);
    let row = WorkoutFormRow::to_edit(id, form, &format!("/workouts/{id}"), options);
    Ok(row.into_response())
}

/// `PUT /workouts/{id}`: the changed row, or the form again with its messages, `422`; `404`
/// when it is not one of the person's.
async fn save_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<WorkoutId>,
    Form(form): Form<WorkoutForm>,
) -> Result<Response, AppError> {
    let options = WorkoutFormOptions::from(workout_form_choices(&user.id).await?);
    let updated = match WorkoutInput::try_from(form.clone()) {
        Ok(input) => {
            update_workout(
                state.workout_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                id,
                input,
            )
            .await
        }
        Err(errors) => Err(UpdateWorkoutError::Invalid(errors)),
    };
    match updated {
        Ok(workout) => Ok(WorkoutRow { workout, options }.into_response()),
        Err(UpdateWorkoutError::Invalid(errors)) => {
            let action = format!("/workouts/{id}");
            let row = WorkoutFormRow {
                errors,
                ..WorkoutFormRow::to_edit(id, form, &action, options)
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, row).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /workouts/{id}`: `200` and nothing, which htmx's `delete` swap takes as the sign
/// to remove the row (it would swap nothing for a `204`); `404` when it is not one of the
/// person's.
async fn remove_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<WorkoutId>,
) -> Result<Response, AppError> {
    delete_workout(state.workout_repo.as_ref(), &user.id, id).await?;
    Ok(StatusCode::OK.into_response())
}

/// The use case's choices are the form's options: the same lists, field by field.
impl From<WorkoutFormChoices> for WorkoutFormOptions {
    fn from(choices: WorkoutFormChoices) -> WorkoutFormOptions {
        let WorkoutFormChoices {} = choices;
        WorkoutFormOptions {}
    }
}

impl From<ListWorkoutsError> for AppError {
    fn from(error: ListWorkoutsError) -> AppError {
        match error {
            ListWorkoutsError::Repo(error) => error.into(),
        }
    }
}

impl From<CreateWorkoutError> for AppError {
    fn from(error: CreateWorkoutError) -> AppError {
        match error {
            CreateWorkoutError::Invalid(errors) => AppError::Invalid(errors),
            CreateWorkoutError::Repo(error) => error.into(),
        }
    }
}

impl From<UpdateWorkoutError> for AppError {
    fn from(error: UpdateWorkoutError) -> AppError {
        match error {
            UpdateWorkoutError::NotFound => AppError::NotFound,
            UpdateWorkoutError::Invalid(errors) => AppError::Invalid(errors),
            UpdateWorkoutError::Repo(error) => error.into(),
        }
    }
}

impl From<DeleteWorkoutError> for AppError {
    fn from(error: DeleteWorkoutError) -> AppError {
        match error {
            DeleteWorkoutError::NotFound => AppError::NotFound,
            DeleteWorkoutError::Repo(error) => error.into(),
        }
    }
}

/// `GET /workouts/{id}`: the workout, with the form that adds a set to it and comes back here.
async fn show_workout(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<WorkoutId>,
) -> Result<Response, AppError> {
    let input = GetWorkoutInput { id };
    let workout = get_workout(state.workout_repo.as_ref(), &user.id, input).await?;
    let options = SetFormOptions::from(
        set_form_choices(
            state.workout_repo.as_ref(),
            state.exercise_repo.as_ref(),
            &user.id,
        )
        .await?,
    );
    let set_form = workout_show::set_form_row(options, id, &format!("/workouts/{id}"));
    let page = WorkoutShowPage {
        layout,
        workout,
        set_form,
    };
    Ok(page.into_response())
}

impl From<GetWorkoutError> for AppError {
    fn from(error: GetWorkoutError) -> AppError {
        match error {
            GetWorkoutError::NotFound => AppError::NotFound,
            GetWorkoutError::Repo(error) => error.into(),
        }
    }
}

/// `GET /sets`: the person's sets, newest first, a page at a time
/// (`?page=2`), under the form that adds one.
async fn show_sets(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing = list_sets(state.set_repo.as_ref(), &user.id, query.page_number()).await?;
    let options = SetFormOptions::from(
        set_form_choices(
            state.workout_repo.as_ref(),
            state.exercise_repo.as_ref(),
            &user.id,
        )
        .await?,
    );
    let new_row = SetFormRow::to_add("/sets", options);
    Ok(SetsIndexPage::new(layout, listing, new_row).into_response())
}

/// `POST /sets`: htmx gets a blank form and the new row, in place of the form; a plain
/// form goes back to the list. A form that does not read, or breaks a rule, comes back with its
/// messages, `422`. A form hosted on another page of this site (its `return_to`, checked by
/// `htmx::local_path`) goes back to that page instead, and its next blank form keeps the
/// references just sent; any other `return_to` is ignored.
async fn add_set(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    hx: HxRequest,
    Form(form): Form<SetForm>,
) -> Result<Response, AppError> {
    let options = SetFormOptions::from(
        set_form_choices(
            state.workout_repo.as_ref(),
            state.exercise_repo.as_ref(),
            &user.id,
        )
        .await?,
    );
    let created = match SetInput::try_from(form.clone()) {
        Ok(input) => {
            create_set(
                state.set_repo.as_ref(),
                state.workout_repo.as_ref(),
                state.exercise_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                input,
            )
            .await
        }
        Err(errors) => Err(CreateSetError::Invalid(errors)),
    };
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/sets")
        .to_string();
    let new_row = SetFormRow::to_add("/sets", options.clone()).after_adding(&form);
    match (created, hx) {
        (Ok(set), HxRequest::Htmx) => {
            let row = SetRow { set, options };
            htmx::fragments([new_row.render(), row.render()])
        }
        (Ok(_), HxRequest::FullPage) => Ok(htmx::redirect(hx, &back_to)),
        (Err(CreateSetError::Invalid(errors)), HxRequest::Htmx) => {
            let new_row = SetFormRow {
                form,
                errors,
                ..new_row
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, new_row).into_response())
        }
        (Err(CreateSetError::Invalid(errors)), HxRequest::FullPage) => {
            let listing = list_sets(state.set_repo.as_ref(), &user.id, PageNumber::first()).await?;
            let new_row = SetFormRow {
                form,
                errors,
                ..new_row
            };
            let page = SetsIndexPage::new(layout, listing, new_row);
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        (Err(error), _) => Err(error.into()),
    }
}

/// `GET /sets/{id}/edit`: the row as a form, filled in; `404` when it is not one of the
/// person's.
async fn edit_set(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<SetId>,
) -> Result<Response, AppError> {
    let set = find_set(state.set_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = SetFormOptions::from(
        set_form_choices(
            state.workout_repo.as_ref(),
            state.exercise_repo.as_ref(),
            &user.id,
        )
        .await?,
    );
    let form = SetForm::from(&set);
    let row = SetFormRow::to_edit(id, form, &format!("/sets/{id}"), options);
    Ok(row.into_response())
}

/// `PUT /sets/{id}`: the changed row, or the form again with its messages, `422`; `404`
/// when it is not one of the person's.
async fn save_set(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<SetId>,
    Form(form): Form<SetForm>,
) -> Result<Response, AppError> {
    let options = SetFormOptions::from(
        set_form_choices(
            state.workout_repo.as_ref(),
            state.exercise_repo.as_ref(),
            &user.id,
        )
        .await?,
    );
    let updated = match SetInput::try_from(form.clone()) {
        Ok(input) => {
            update_set(
                state.set_repo.as_ref(),
                state.workout_repo.as_ref(),
                state.exercise_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                id,
                input,
            )
            .await
        }
        Err(errors) => Err(UpdateSetError::Invalid(errors)),
    };
    match updated {
        Ok(set) => Ok(SetRow { set, options }.into_response()),
        Err(UpdateSetError::Invalid(errors)) => {
            let action = format!("/sets/{id}");
            let row = SetFormRow {
                errors,
                ..SetFormRow::to_edit(id, form, &action, options)
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, row).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /sets/{id}`: `200` and nothing, which htmx's `delete` swap takes as the sign
/// to remove the row (it would swap nothing for a `204`); `404` when it is not one of the
/// person's.
async fn remove_set(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<SetId>,
) -> Result<Response, AppError> {
    delete_set(state.set_repo.as_ref(), &user.id, id).await?;
    Ok(StatusCode::OK.into_response())
}

/// The use case's choices are the form's options: the same lists, field by field.
impl From<SetFormChoices> for SetFormOptions {
    fn from(choices: SetFormChoices) -> SetFormOptions {
        let SetFormChoices { workout, exercise } = choices;
        SetFormOptions { workout, exercise }
    }
}

impl From<ListSetsError> for AppError {
    fn from(error: ListSetsError) -> AppError {
        match error {
            ListSetsError::Repo(error) => error.into(),
        }
    }
}

impl From<CreateSetError> for AppError {
    fn from(error: CreateSetError) -> AppError {
        match error {
            CreateSetError::Invalid(errors) => AppError::Invalid(errors),
            CreateSetError::Repo(error) => error.into(),
        }
    }
}

impl From<UpdateSetError> for AppError {
    fn from(error: UpdateSetError) -> AppError {
        match error {
            UpdateSetError::NotFound => AppError::NotFound,
            UpdateSetError::Invalid(errors) => AppError::Invalid(errors),
            UpdateSetError::Repo(error) => error.into(),
        }
    }
}

impl From<DeleteSetError> for AppError {
    fn from(error: DeleteSetError) -> AppError {
        match error {
            DeleteSetError::NotFound => AppError::NotFound,
            DeleteSetError::Repo(error) => error.into(),
        }
    }
}
