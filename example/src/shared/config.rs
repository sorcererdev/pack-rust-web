//! The settings the app runs with, from the environment (and `.env`, which main.rs loads).

/// Where the database is, where to listen, and whether the session cookie needs HTTPS.
///
/// Example: with nothing set, `Config::from_env()` is `sqlite:data/dev.db` on `127.0.0.1:3000`,
/// with secure cookies only in a release build.
#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind: String,
    pub secure_cookies: bool,
}

impl Config {
    pub fn from_env() -> Config {
        Config {
            database_url: setting("DATABASE_URL", "sqlite:data/dev.db"),
            bind: setting("BIND", "127.0.0.1:3000"),
            secure_cookies: secure_cookies(),
        }
    }
}

fn setting(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

/// A release build sends the session cookie over HTTPS only; `SECURE_COOKIES=false` turns that
/// off (a release build tried on plain http://localhost).
fn secure_cookies() -> bool {
    match std::env::var("SECURE_COOKIES") {
        Ok(value) => value != "false",
        Err(_) => !cfg!(debug_assertions),
    }
}
