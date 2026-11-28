//! The page for a path nothing serves.

use askama::Template;
use askama_web::WebTemplate;
use axum::http::StatusCode;

use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "shared/pages/not_found.html")]
pub struct NotFoundPage {
    pub layout: Layout,
}

/// The router's fallback: `404` and this page.
pub async fn show(layout: Layout) -> (StatusCode, NotFoundPage) {
    (StatusCode::NOT_FOUND, NotFoundPage { layout })
}
