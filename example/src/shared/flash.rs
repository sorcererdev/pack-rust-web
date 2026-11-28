//! A one-time message for the next page ("Welcome back"), kept in the session until shown.

use serde::{Deserialize, Serialize};
use tower_sessions::Session;

const KEY: &str = "flash";

/// The message and how it looks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flash {
    pub kind: FlashKind,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlashKind {
    Success,
    Problem,
}

impl Flash {
    pub fn success(message: impl Into<String>) -> Flash {
        Flash {
            kind: FlashKind::Success,
            message: message.into(),
        }
    }

    pub fn problem(message: impl Into<String>) -> Flash {
        Flash {
            kind: FlashKind::Problem,
            message: message.into(),
        }
    }

    /// The `<al-alert variant>` it is drawn with.
    pub fn variant(&self) -> &'static str {
        match self.kind {
            FlashKind::Success => "success",
            FlashKind::Problem => "destructive",
        }
    }
}

/// Keeps `flash` for the next page that shows the layout. A session that cannot be written loses
/// the message, which is only a nicety.
pub async fn set(session: &Session, flash: Flash) {
    if let Err(error) = session.insert(KEY, flash).await {
        tracing::warn!("a flash message was lost: {error}");
    }
}

/// The waiting message, removed from the session so it shows once.
pub async fn take(session: &Session) -> Option<Flash> {
    session.remove(KEY).await.ok().flatten()
}
