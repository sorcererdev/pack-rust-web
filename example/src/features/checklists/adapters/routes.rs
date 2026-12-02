//! The checklists routes: each handler calls one use case and renders a page, a
//! component, or a redirect.

use crate::app::AppState;
use axum::Router;

// The tests sit here, not at the end: `spellbook new endpoint` adds each handler at the end.
#[cfg(test)]
#[path = "routes_test.rs"]
mod tests;

// The comment inside the router is where `spellbook new crud` and `endpoint` add their route
// lines. Keep it: cargo fmt leaves a comment on a line of its own, but joins a lone
// `Router::new().route(...)` into one line that has no place to insert after.
pub fn routes() -> Router<AppState> {
    Router::new()
        // routes
        .merge(crate::features::checklists::adapters::checklist_routes::routes())
}
