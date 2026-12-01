//! What the aggregate pages need from the app, owned by the routes step: `aggregate-routes` writes
//! this file once, when it is missing, and never changes it, so the pages do not depend on the
//! app's own shared files (which an older app, or a person, may have written differently).

use std::str::FromStr;

use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

/// What a `PUT` or `DELETE` sent by htmx answers when it worked: `200` with `HX-Redirect`, which
/// htmx follows as a full page load. A path that is not a header value goes to `/`.
///
/// Example: `navigate_to("/workouts/7")` sends the browser to that workout's page.
pub fn navigate_to(to: &str) -> Response {
    let target = HeaderValue::from_str(to).unwrap_or_else(|_| HeaderValue::from_static("/"));
    (StatusCode::OK, [("HX-Redirect", target)]).into_response()
}

/// A number of the type a method takes (`u32`, `i64`, `f64`, …), read from its field.
///
/// Example: `number::<u32>("12")` is `Ok(12)`; `number::<u32>("-1")` is `Enter a number`.
pub fn number<T: FromStr>(typed: &str) -> Result<T, String> {
    typed
        .trim()
        .parse()
        .map_err(|_| "Enter a number".to_string())
}

/// What the route tests of the aggregate pages need beyond the app's `TestApp`.
#[cfg(test)]
pub mod testing {
    use axum::body::Body;
    use axum::http::{Request, header};
    use tower::ServiceExt;

    use crate::shared::test::TestApp;

    /// The status a write sent from another site's page gets, with no body: the cross-origin guard
    /// must refuse it (`403`).
    ///
    /// Example: `from_another_site(&app, "DELETE", "/workouts/7").await` is `403`.
    pub async fn from_another_site(app: &TestApp, method: &str, path: &str) -> u16 {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header("Sec-Fetch-Site", "cross-site")
            .body(Body::empty())
            .unwrap();
        let response = app.router.clone().oneshot(request).await.unwrap();
        response.status().as_u16()
    }

    /// `form` with `name`'s value replaced by `value`: a good form made bad in one field.
    ///
    /// Example: `with_field(form, "reps", "x")` sends `reps=x` and every other field as it was.
    pub fn with_field(
        form: Vec<(&'static str, String)>,
        name: &str,
        value: &str,
    ) -> Vec<(&'static str, String)> {
        form.into_iter()
            .map(|(field, old)| {
                if field == name {
                    (field, value.to_string())
                } else {
                    (field, old)
                }
            })
            .collect()
    }
}
