//! Sessions, kept in SQLite: a cookie holds only the session's id.

use sqlx::SqlitePool;
use time::Duration;
use tower_sessions::cookie::SameSite;
use tower_sessions::{Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::SqliteStore;

/// The session layer over the app's database. It makes its own `tower_sessions` table the first
/// time. The cookie is `HttpOnly` and `SameSite=Lax` (a cross-site POST carries no session), sent
/// over HTTPS only when `secure`, and a session ends after 30 days without a visit.
pub async fn layer(
    pool: SqlitePool,
    secure: bool,
) -> Result<SessionManagerLayer<SqliteStore>, sqlx::Error> {
    let store = SqliteStore::new(pool);
    store.migrate().await?;
    Ok(SessionManagerLayer::new(store)
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_secure(secure)
        .with_expiry(Expiry::OnInactivity(Duration::days(30))))
}
