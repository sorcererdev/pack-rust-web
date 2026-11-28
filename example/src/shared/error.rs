//! The app's errors as responses, chosen in this one place.

use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;
use crate::shared::pages::not_found::NotFoundPage;
use crate::shared::pages::server_error::ServerErrorPage;
use crate::shared::repo::RepoError;

/// What a handler returns when it cannot answer normally. A handler turns its use case's error
/// into one of these with a `From` impl in its routes.rs.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// `404` and the not-found page.
    #[error("not found")]
    NotFound,
    /// `422` and the messages (a handler usually re-renders its form with them instead).
    #[error("invalid input")]
    Invalid(FieldErrors),
    /// `303` to the log-in page.
    #[error("log in first")]
    Unauthorized,
    /// `500` and the error page; the reason goes to the log, never to the browser.
    #[error("internal error: {0}")]
    Internal(String),
}

impl From<RepoError> for AppError {
    fn from(error: RepoError) -> AppError {
        AppError::Internal(error.to_string())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                NotFoundPage {
                    layout: Layout::anonymous(),
                },
            )
                .into_response(),
            AppError::Invalid(errors) => {
                (StatusCode::UNPROCESSABLE_ENTITY, format!("{errors:?}")).into_response()
            }
            AppError::Unauthorized => {
                (StatusCode::SEE_OTHER, [(header::LOCATION, "/log-in")]).into_response()
            }
            AppError::Internal(reason) => {
                tracing::error!("{reason}");
                let page = ServerErrorPage {
                    layout: Layout::anonymous(),
                };
                (StatusCode::INTERNAL_SERVER_ERROR, page).into_response()
            }
        }
    }
}
