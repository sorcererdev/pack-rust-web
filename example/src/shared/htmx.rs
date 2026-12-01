//! htmx on the server: whether htmx sent the request, and a redirect that works either way.

use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};

use crate::shared::error::AppError;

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

/// Several components sent as one htmx response, in order, such as a blank add form followed by
/// the row it just added: the swap puts them all where the target was.
///
/// Example: `fragments([form.render(), row.render()])` answers `200` with both, one after the other.
pub fn fragments(
    rendered: impl IntoIterator<Item = askama::Result<String>>,
) -> Result<Response, AppError> {
    let html = rendered
        .into_iter()
        .collect::<askama::Result<String>>()
        .map_err(|error| AppError::Internal(error.to_string()))?;
    Ok(Html(html).into_response())
}

/// `to` when it is a path on this site, safe to send the browser to: it starts with exactly one
/// `/`, and holds no `\`, no control character and no encoded slash. Anything else is `None`,
/// so a form field such as `return_to` can never send a person to another site.
///
/// Example: `local_path("/projects/7")` is `Some("/projects/7")`; `local_path("//evil.example")`,
/// `local_path("https://evil.example")` and `local_path("")` are `None`.
pub fn local_path(to: &str) -> Option<&str> {
    let lowered = to.to_ascii_lowercase();
    let on_this_site = to.starts_with('/') && !to.starts_with("//");
    let unsafe_character = to.contains('\\') || to.chars().any(char::is_control);
    // Browsers read `\` as `/`, and a decoded `%2F` or `%5C` would make `//`.
    let encoded_slash = lowered.contains("%2f") || lowered.contains("%5c");
    (on_this_site && !unsafe_character && !encoded_slash).then_some(to)
}

/// Sends htmx's browser on to `to`: `200` with `HX-Redirect`, which htmx follows
/// with a full page load before it swaps anything. What a `PUT` or `DELETE` that htmx sent
/// answers on success; a `303` would not do, since `fetch` follows it itself and htmx would swap
/// the page it lands on into the form.
///
/// Example: after an edit, `navigate_to("/projects/7")` shows the project's page.
pub fn navigate_to(to: &str) -> Response {
    let target = HeaderValue::from_str(to).unwrap_or_else(|_| HeaderValue::from_static("/"));
    (StatusCode::OK, [("HX-Redirect", target)]).into_response()
}
#[cfg(test)]
#[path = "htmx_test.rs"]
mod tests;
