//! htmx on the server: whether htmx sent the request, and a redirect that works either way.

use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

/// Who asked: htmx (send a component, a fragment) or the browser itself (send a page or a
/// redirect). Read from the `HX-Request` header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HxRequest {
    Htmx,
    FullPage,
}

impl<S: Send + Sync> FromRequestParts<S> for HxRequest {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<HxRequest, Infallible> {
        let by_htmx = parts
            .headers
            .get("HX-Request")
            .is_some_and(|value| value == "true");
        Ok(if by_htmx {
            HxRequest::Htmx
        } else {
            HxRequest::FullPage
        })
    }
}

/// Sends the browser to `to`: `HX-Redirect` for htmx (which follows it with a full page load),
/// `303 See Other` for a plain request.
///
/// Example: after a form posts, `redirect(hx, "/")` lands on the home page either way.
pub fn redirect(hx: HxRequest, to: &str) -> Response {
    let target = HeaderValue::from_str(to).unwrap_or_else(|_| HeaderValue::from_static("/"));
    match hx {
        HxRequest::Htmx => (StatusCode::NO_CONTENT, [("HX-Redirect", target)]).into_response(),
        HxRequest::FullPage => {
            (StatusCode::SEE_OTHER, [(header::LOCATION, target)]).into_response()
        }
    }
}
