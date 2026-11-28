use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::middleware;
use axum::routing::get;
use tower::ServiceExt;

use super::*;

/// A router with one route for every method, behind the guard.
fn guarded() -> Router {
    Router::new()
        .route("/thing", get(ok).post(ok).put(ok).delete(ok))
        .layer(middleware::from_fn(refuse_cross_origin))
}

async fn ok() -> &'static str {
    "ok"
}

async fn status_of(method: &str, headers: &[(&str, &str)]) -> StatusCode {
    let request = headers
        .iter()
        .fold(
            Request::builder()
                .method(method)
                .uri("/thing")
                .header("Host", "app.test"),
            |request, (name, value)| request.header(*name, *value),
        )
        .body(Body::empty())
        .unwrap();
    guarded().oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn cross_site_writes_are_refused() {
    for method in ["POST", "PUT", "DELETE"] {
        let status = status_of(method, &[("Sec-Fetch-Site", "cross-site")]).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method}");
    }
}

#[tokio::test]
async fn a_sibling_subdomain_is_refused_too() {
    assert_eq!(
        status_of("POST", &[("Sec-Fetch-Site", "same-site")]).await,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn same_origin_htmx_writes_pass() {
    for method in ["POST", "PUT", "DELETE"] {
        let headers = [("Sec-Fetch-Site", "same-origin"), ("HX-Request", "true")];
        assert_eq!(
            status_of(method, &headers).await,
            StatusCode::OK,
            "{method}"
        );
    }
}

#[tokio::test]
async fn an_origin_matching_the_host_passes_without_sec_fetch_site() {
    let status = status_of("POST", &[("Origin", "http://app.test")]).await;

    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_foreign_origin_is_refused() {
    assert_eq!(
        status_of("POST", &[("Origin", "https://evil.test")]).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status_of("POST", &[("Origin", "null")]).await,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn a_write_with_neither_header_is_refused() {
    for method in ["POST", "PUT", "DELETE"] {
        assert_eq!(
            status_of(method, &[]).await,
            StatusCode::FORBIDDEN,
            "{method}"
        );
    }
}

#[tokio::test]
async fn reads_pass_from_anywhere() {
    assert_eq!(
        status_of("GET", &[("Sec-Fetch-Site", "cross-site")]).await,
        StatusCode::OK
    );
    assert_eq!(status_of("GET", &[]).await, StatusCode::OK);
}
