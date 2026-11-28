//! The cross-origin guard (no per-form tokens): a request that can change something must come
//! from this site's own pages.
//!
//! Browsers say where a request comes from. `Sec-Fetch-Site` is `same-origin` for this site's own
//! pages (htmx's `fetch` and plain forms alike) and `cross-site` for another site's; older
//! browsers send `Origin` instead. GET, HEAD and OPTIONS change nothing (no handler may change
//! data on them), so they always pass. This is the model of Go 1.25's CrossOriginProtection,
//! stricter in one way: an unsafe request with neither header is refused, since every browser
//! sends one of them. The session cookie is also `SameSite=Lax`, so a cross-site POST carries no
//! session even before this guard.

use axum::extract::Request;
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// Passes a request that changes nothing, or that comes from this site; refuses the rest with
/// `403 Forbidden`.
///
/// Example: a POST with `Sec-Fetch-Site: cross-site` is refused; the same POST with
/// `Sec-Fetch-Site: same-origin` reaches its handler.
pub async fn refuse_cross_origin(request: Request, next: Next) -> Response {
    if changes_nothing(request.method()) || comes_from_this_site(request.headers()) {
        next.run(request).await
    } else {
        (StatusCode::FORBIDDEN, "cross-origin request refused").into_response()
    }
}

fn changes_nothing(method: &Method) -> bool {
    matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS)
}

/// `Sec-Fetch-Site` decides when it is there (`none` is the person typing the URL); otherwise
/// `Origin` must name the host the request was sent to; with neither, the request is refused.
fn comes_from_this_site(headers: &HeaderMap) -> bool {
    if let Some(site) = headers.get("Sec-Fetch-Site") {
        return site == "same-origin" || site == "none";
    }
    match (headers.get(header::ORIGIN), headers.get(header::HOST)) {
        (Some(origin), Some(host)) => origin_host(origin.to_str().unwrap_or_default())
            .is_some_and(|origin_host| Some(origin_host) == host.to_str().ok()),
        _ => false,
    }
}

/// `https://example.com:8443` → `example.com:8443`; `null` and other non-URLs → none.
fn origin_host(origin: &str) -> Option<&str> {
    origin
        .split_once("://")
        .map(|(_, host)| host)
        .filter(|host| !host.is_empty())
}

#[cfg(test)]
#[path = "csrf_test.rs"]
mod tests;
