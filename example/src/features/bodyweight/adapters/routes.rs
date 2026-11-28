//! The bodyweight routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::bodyweight::adapters::components::weigh_in_form::WeighInForm;
use crate::features::bodyweight::adapters::components::weigh_in_form::WeighInFormOptions;
use crate::features::bodyweight::adapters::components::weigh_in_form::WeighInFormRow;
use crate::features::bodyweight::adapters::components::weigh_in_row::WeighInRow;
use crate::features::bodyweight::adapters::components::weight_trend::WeightTrend;
use crate::features::bodyweight::adapters::pages::bodyweight_index::BodyweightIndexPage;
use crate::features::bodyweight::adapters::pages::bodyweight_trend::BodyweightTrendPage;
use crate::features::bodyweight::domain::weigh_in::WeighInId;
use crate::features::bodyweight::domain::weigh_in::WeighInInput;
use crate::features::bodyweight::usecases::create_weigh_in::CreateWeighInError;
use crate::features::bodyweight::usecases::create_weigh_in::create_weigh_in;
use crate::features::bodyweight::usecases::delete_weigh_in::DeleteWeighInError;
use crate::features::bodyweight::usecases::delete_weigh_in::delete_weigh_in;
use crate::features::bodyweight::usecases::find_weigh_in::find_weigh_in;
use crate::features::bodyweight::usecases::list_bodyweight::ListBodyweightError;
use crate::features::bodyweight::usecases::list_bodyweight::list_bodyweight;
use crate::features::bodyweight::usecases::update_weigh_in::UpdateWeighInError;
use crate::features::bodyweight::usecases::update_weigh_in::update_weigh_in;
use crate::features::bodyweight::usecases::weigh_in_form_choices::WeighInFormChoices;
use crate::features::bodyweight::usecases::weigh_in_form_choices::weigh_in_form_choices;
use crate::features::bodyweight::usecases::weight_series::{
    WeightSeriesError, WeightSeriesInput, weight_series,
};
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
        .route("/bodyweight/trend", get(show_weight_trend))
        .route("/bodyweight", get(show_bodyweight).post(add_weigh_in))
        .route(
            "/bodyweight/{id}",
            put(save_weigh_in).delete(remove_weigh_in),
        )
        .route("/bodyweight/{id}/edit", get(edit_weigh_in))
}

/// `GET /bodyweight`: the person's bodyweight, newest first, a page at a time
/// (`?page=2`), under the form that adds one.
async fn show_bodyweight(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let listing =
        list_bodyweight(state.weigh_in_repo.as_ref(), &user.id, query.page_number()).await?;
    let options = WeighInFormOptions::from(weigh_in_form_choices(&user.id).await?);
    let new_row = WeighInFormRow::to_add("/bodyweight", options);
    Ok(BodyweightIndexPage::new(layout, listing, new_row).into_response())
}

/// `POST /bodyweight`: htmx gets a blank form and the new row, in place of the form; a plain
/// form goes back to the list. A form that does not read, or breaks a rule, comes back with its
/// messages, `422`. A form hosted on another page of this site (its `return_to`, checked by
/// `htmx::local_path`) goes back to that page instead, and its next blank form keeps the
/// references just sent; any other `return_to` is ignored.
async fn add_weigh_in(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    hx: HxRequest,
    Form(form): Form<WeighInForm>,
) -> Result<Response, AppError> {
    let options = WeighInFormOptions::from(weigh_in_form_choices(&user.id).await?);
    let created = match WeighInInput::try_from(form.clone()) {
        Ok(input) => {
            create_weigh_in(
                state.weigh_in_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                input,
            )
            .await
        }
        Err(errors) => Err(CreateWeighInError::Invalid(errors)),
    };
    let back_to = htmx::local_path(&form.return_to)
        .unwrap_or("/bodyweight")
        .to_string();
    let new_row = WeighInFormRow::to_add("/bodyweight", options.clone()).after_adding(&form);
    match (created, hx) {
        (Ok(weigh_in), HxRequest::Htmx) => {
            let row = WeighInRow { weigh_in, options };
            htmx::fragments([new_row.render(), row.render()])
        }
        (Ok(_), HxRequest::FullPage) => Ok(htmx::redirect(hx, &back_to)),
        (Err(CreateWeighInError::Invalid(errors)), HxRequest::Htmx) => {
            let new_row = WeighInFormRow {
                form,
                errors,
                ..new_row
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, new_row).into_response())
        }
        (Err(CreateWeighInError::Invalid(errors)), HxRequest::FullPage) => {
            let listing =
                list_bodyweight(state.weigh_in_repo.as_ref(), &user.id, PageNumber::first())
                    .await?;
            let new_row = WeighInFormRow {
                form,
                errors,
                ..new_row
            };
            let page = BodyweightIndexPage::new(layout, listing, new_row);
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        (Err(error), _) => Err(error.into()),
    }
}

/// `GET /bodyweight/{id}/edit`: the row as a form, filled in; `404` when it is not one of the
/// person's.
async fn edit_weigh_in(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<WeighInId>,
) -> Result<Response, AppError> {
    let weigh_in = find_weigh_in(state.weigh_in_repo.as_ref(), &user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = WeighInFormOptions::from(weigh_in_form_choices(&user.id).await?);
    let form = WeighInForm::from(&weigh_in);
    let row = WeighInFormRow::to_edit(id, form, &format!("/bodyweight/{id}"), options);
    Ok(row.into_response())
}

/// `PUT /bodyweight/{id}`: the changed row, or the form again with its messages, `422`; `404`
/// when it is not one of the person's.
async fn save_weigh_in(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<WeighInId>,
    Form(form): Form<WeighInForm>,
) -> Result<Response, AppError> {
    let options = WeighInFormOptions::from(weigh_in_form_choices(&user.id).await?);
    let updated = match WeighInInput::try_from(form.clone()) {
        Ok(input) => {
            update_weigh_in(
                state.weigh_in_repo.as_ref(),
                state.clock.as_ref(),
                &user.id,
                id,
                input,
            )
            .await
        }
        Err(errors) => Err(UpdateWeighInError::Invalid(errors)),
    };
    match updated {
        Ok(weigh_in) => Ok(WeighInRow { weigh_in, options }.into_response()),
        Err(UpdateWeighInError::Invalid(errors)) => {
            let action = format!("/bodyweight/{id}");
            let row = WeighInFormRow {
                errors,
                ..WeighInFormRow::to_edit(id, form, &action, options)
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, row).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

/// `DELETE /bodyweight/{id}`: `200` and nothing, which htmx's `delete` swap takes as the sign
/// to remove the row (it would swap nothing for a `204`); `404` when it is not one of the
/// person's.
async fn remove_weigh_in(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<WeighInId>,
) -> Result<Response, AppError> {
    delete_weigh_in(state.weigh_in_repo.as_ref(), &user.id, id).await?;
    Ok(StatusCode::OK.into_response())
}

/// The use case's choices are the form's options: the same lists, field by field.
impl From<WeighInFormChoices> for WeighInFormOptions {
    fn from(choices: WeighInFormChoices) -> WeighInFormOptions {
        let WeighInFormChoices {} = choices;
        WeighInFormOptions {}
    }
}

impl From<ListBodyweightError> for AppError {
    fn from(error: ListBodyweightError) -> AppError {
        match error {
            ListBodyweightError::Repo(error) => error.into(),
        }
    }
}

impl From<CreateWeighInError> for AppError {
    fn from(error: CreateWeighInError) -> AppError {
        match error {
            CreateWeighInError::Invalid(errors) => AppError::Invalid(errors),
            CreateWeighInError::Repo(error) => error.into(),
        }
    }
}

impl From<UpdateWeighInError> for AppError {
    fn from(error: UpdateWeighInError) -> AppError {
        match error {
            UpdateWeighInError::NotFound => AppError::NotFound,
            UpdateWeighInError::Invalid(errors) => AppError::Invalid(errors),
            UpdateWeighInError::Repo(error) => error.into(),
        }
    }
}

impl From<DeleteWeighInError> for AppError {
    fn from(error: DeleteWeighInError) -> AppError {
        match error {
            DeleteWeighInError::NotFound => AppError::NotFound,
            DeleteWeighInError::Repo(error) => error.into(),
        }
    }
}

/// `GET /bodyweight/trend`.
async fn show_weight_trend(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let input = WeightSeriesInput { days: 90 };
    let points = weight_series(
        state.weigh_in_repo.as_ref(),
        &user.id,
        input,
        state.clock.as_ref(),
    )
    .await?;
    let chart = WeightTrend::new(points).chart;
    Ok(BodyweightTrendPage { layout, chart }.into_response())
}

impl From<WeightSeriesError> for AppError {
    fn from(error: WeightSeriesError) -> AppError {
        match error {
            WeightSeriesError::Repo(error) => error.into(),
        }
    }
}
