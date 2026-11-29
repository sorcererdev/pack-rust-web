//! `CurrentUser`: the signed-in person, for every handler that needs one.

use std::str::FromStr;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use tower_sessions::Session;

use crate::app::AppState;
use crate::features::accounts::domain::email::Email;
use crate::features::accounts::domain::user::UserId;
use crate::shared::error::AppError;
use crate::shared::htmx::{self, HxRequest};
use crate::shared::signed_in;

/// The signed-in user. A handler that takes it answers only signed-in people: anyone else is
/// sent to `/log-in` (`303`, or `HX-Redirect` when htmx asked).
///
/// Example: `async fn show(user: CurrentUser) -> … { list_projects(…, &user.id) }`.
#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: UserId,
    pub email: Email,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<CurrentUser, Response> {
        let hx = HxRequest::from_request_parts(parts, state)
            .await
            .unwrap_or(HxRequest::FullPage);
        let session = Session::from_request_parts(parts, state)
            .await
            .map_err(|_| {
                AppError::Internal("the session layer is missing".into()).into_response()
            })?;
        let Some(user_id) = signed_in_user_id(&session).await else {
            return Err(htmx::redirect(hx, "/log-in"));
        };
        match state.users.find(&user_id).await {
            Ok(Some(user)) => Ok(CurrentUser {
                id: user.id,
                email: user.email,
            }),
            Ok(None) => Err(htmx::redirect(hx, "/log-in")),
            Err(error) => Err(AppError::from(error).into_response()),
        }
    }
}

/// The id the session holds; none when nobody is signed in.
async fn signed_in_user_id(session: &Session) -> Option<UserId> {
    let signed_in = signed_in::recall(session).await?;
    UserId::from_str(&signed_in.user_id).ok()
}
