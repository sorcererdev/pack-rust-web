//! The checklist pages: the list, each checklist's page.
//! Each handler calls one use case, never a repository.

use axum::Router;
use axum::extract::Path;
use axum::extract::State;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::get;

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::checklists::adapters::pages::checklist_show::{
    ChecklistOptions, ChecklistShowPage,
};
use crate::features::checklists::adapters::pages::checklists_index::ChecklistsIndexPage;
use crate::features::checklists::domain::checklist::*;
use crate::features::checklists::usecases::find_checklist::{FindChecklistError, find_checklist};
use crate::features::checklists::usecases::list_checklists::list_checklists;
use crate::shared::error::AppError;
use crate::shared::layout::Layout;

#[cfg(test)]
#[path = "checklist_routes_test.rs"]
mod tests;

/// The checklist routes, which the feature's router merges.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/checklists", get(show_checklists))
        .route("/checklists/{id}", get(show_checklist))
}

/// `GET /checklists`: every checklist, newest first, each linking to its page.
async fn show_checklists(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let rows = list_checklists(&*state.checklist_repo, &user.id).await?;
    Ok(ChecklistsIndexPage { layout, rows }.into_response())
}

/// `GET /checklists/{id}`: the checklist's page; `404` when there is none.
async fn show_checklist(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<ChecklistId>,
) -> Result<Response, AppError> {
    let checklist = find_checklist(&*state.checklist_repo, &user.id, &id).await?;
    let page = checklist_page(&state, &user, layout, checklist).await?;
    Ok(page.into_response())
}

/// The page of `checklist`.
/// The one place the page is put together.
async fn checklist_page(
    state: &AppState,
    user: &CurrentUser,
    layout: Layout,
    checklist: Checklist,
) -> Result<ChecklistShowPage, AppError> {
    let options = checklist_options(state, user).await?;
    Ok(ChecklistShowPage {
        layout,
        checklist,
        options,
    })
}

/// The choices of each `<select>` on the pages, one list per reference to another root: the
/// person's own rows, or every row of a shared root.
#[allow(
    unused_variables,
    reason = "a root whose forms name no other root reads no list"
)]
async fn checklist_options(
    state: &AppState,
    user: &CurrentUser,
) -> Result<ChecklistOptions, AppError> {
    Ok(ChecklistOptions {})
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

impl From<FindChecklistError> for AppError {
    fn from(error: FindChecklistError) -> AppError {
        match error {
            FindChecklistError::NotFound => AppError::NotFound,
            FindChecklistError::Repo(error) => error.into(),
        }
    }
}
