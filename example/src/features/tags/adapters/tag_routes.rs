//! The tag pages: the list, each tag's page.
//! Each handler calls one use case, never a repository.

use axum::Router;
use axum::extract::Path;
use axum::extract::State;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::get;

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::tags::adapters::pages::tag_show::{TagOptions, TagShowPage};
use crate::features::tags::adapters::pages::tags_index::TagsIndexPage;
use crate::features::tags::domain::tag::*;
use crate::features::tags::usecases::find_tag::{FindTagError, find_tag};
use crate::features::tags::usecases::list_tags::list_tags;
use crate::shared::error::AppError;
use crate::shared::layout::Layout;

#[cfg(test)]
#[path = "tag_routes_test.rs"]
mod tests;

/// The tag routes, which the feature's router merges.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/tags", get(show_tags))
        .route("/tags/{id}", get(show_tag))
}

/// `GET /tags`: every tag, newest first, each linking to its page.
async fn show_tags(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let rows = list_tags(&*state.tag_repo, &user.id).await?;
    Ok(TagsIndexPage { layout, rows }.into_response())
}

/// `GET /tags/{id}`: the tag's page; `404` when there is none.
async fn show_tag(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<TagId>,
) -> Result<Response, AppError> {
    let tag = find_tag(&*state.tag_repo, &user.id, &id).await?;
    let page = tag_page(&state, &user, layout, tag).await?;
    Ok(page.into_response())
}

/// The page of `tag`.
/// The one place the page is put together.
async fn tag_page(
    state: &AppState,
    user: &CurrentUser,
    layout: Layout,
    tag: Tag,
) -> Result<TagShowPage, AppError> {
    let options = tag_options(state, user).await?;
    Ok(TagShowPage {
        layout,
        tag,
        options,
    })
}

/// The choices of each `<select>` on the pages, one list per reference to another root: the
/// person's own rows, or every row of a shared root.
#[allow(
    unused_variables,
    reason = "a root whose forms name no other root reads no list"
)]
async fn tag_options(state: &AppState, user: &CurrentUser) -> Result<TagOptions, AppError> {
    Ok(TagOptions {})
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

impl From<FindTagError> for AppError {
    fn from(error: FindTagError) -> AppError {
        match error {
            FindTagError::NotFound => AppError::NotFound,
            FindTagError::Repo(error) => error.into(),
        }
    }
}
