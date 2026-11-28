//! What the page layout (`layout/base.html`) shows around every page: who is signed in and the
//! flash message. Every page struct has a `layout: Layout` field.

use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use tower_sessions::Session;

use crate::shared::flash::{self, Flash};
use crate::shared::signed_in;

/// A handler takes `layout: Layout` and passes it to its page.
///
/// Example: `async fn show(layout: Layout) -> HomePage { HomePage { layout } }`.
#[derive(Debug, Clone, Default)]
pub struct Layout {
    pub signed_in_as: Option<String>,
    pub flash: Option<Flash>,
}

impl Layout {
    /// The layout for a page drawn without a request to read (the error pages).
    pub fn anonymous() -> Layout {
        Layout::default()
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Layout {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Layout, Infallible> {
        let Ok(session) = Session::from_request_parts(parts, state).await else {
            return Ok(Layout::anonymous());
        };
        Ok(Layout {
            signed_in_as: signed_in::recall(&session).await.map(|who| who.email),
            flash: flash::take(&session).await,
        })
    }
}
