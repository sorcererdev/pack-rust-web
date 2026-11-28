//! Who is signed in, as the session remembers it: written at log-in, read by the layout and by
//! `CurrentUser`, forgotten at log-out.

use serde::{Deserialize, Serialize};
use tower_sessions::Session;

const KEY: &str = "signed_in";

/// The signed-in person's id (as text, so this file needs no feature's types) and email.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedIn {
    pub user_id: String,
    pub email: String,
}

/// Starts a signed-in session. The session gets a new id first, so an id someone planted before
/// log-in is worth nothing after it.
pub async fn remember(
    session: &Session,
    signed_in: &SignedIn,
) -> Result<(), tower_sessions::session::Error> {
    session.cycle_id().await?;
    session.insert(KEY, signed_in).await
}

/// Who is signed in; none when nobody is (or the session cannot be read).
pub async fn recall(session: &Session) -> Option<SignedIn> {
    session.get(KEY).await.ok().flatten()
}

/// Ends the session: its row is deleted and the cookie cleared.
pub async fn forget(session: &Session) -> Result<(), tower_sessions::session::Error> {
    session.flush().await
}
