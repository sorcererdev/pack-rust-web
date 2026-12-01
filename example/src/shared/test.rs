//! The test harness: the whole app over a fresh in-memory database, driven request by request.
//! `#![cfg(test)]` keeps it out of the server.
#![cfg(test)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, header};
use http_body_util::BodyExt;
use sqlx::SqlitePool;
use tower::ServiceExt;

use crate::app;
use crate::features::accounts::adapters::sqlite_user_repo::SqliteUserRepo;
use crate::features::accounts::domain::email::Email;
use crate::features::accounts::domain::password;
use crate::features::accounts::domain::user::{User, UserId};
use crate::features::accounts::ports::user_repo::UserRepo;
use crate::shared::clock::FixedClock;
use crate::shared::{db, sessions};

/// The password every test user has.
pub const PASSWORD: &str = "correct horse battery";

/// The app as the server runs it (the router, every layer, the migrations), on its own
/// in-memory database, with a fixed clock. A signed-in copy carries the session cookie.
///
/// Example:
/// `let app = TestApp::new().await.signed_up_as("ana@example.test").await;`
/// `assert_eq!(app.get("/account").await.status, 200);`
pub struct TestApp {
    pub router: Router,
    pub pool: SqlitePool,
    cookie: Option<String>,
    signed_in: Option<UserId>,
}

/// A response with its body read into text.
#[derive(Debug)]
pub struct TestResponse {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: String,
}

impl TestResponse {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }
}

impl TestApp {
    pub async fn new() -> TestApp {
        let pool = db::in_memory().await;
        let sessions = sessions::layer(pool.clone(), false).await.unwrap();
        let state = app::state(&pool, Arc::new(FixedClock::default()));
        TestApp {
            router: app::build(state, sessions),
            pool,
            cookie: None,
            signed_in: None,
        }
    }

    /// This app, signed in as a new account made through the sign-up form.
    pub async fn signed_up_as(self, email: &str) -> TestApp {
        let response = self
            .post_form("/sign-up", &[("email", email), ("password", PASSWORD)])
            .await;
        assert_eq!(response.status, 303, "sign-up failed: {}", response.body);
        let email = Email::parse(email).unwrap();
        let user = SqliteUserRepo::new(self.pool.clone())
            .find_by_email(&email)
            .await
            .unwrap()
            .unwrap();
        TestApp {
            signed_in: Some(user.id),
            ..self.with_cookie_from(&response)
        }
    }

    /// The id of the person this app signed up as.
    pub fn user_id(&self) -> UserId {
        self.signed_in
            .expect("sign up first: TestApp::signed_up_as")
    }

    /// This app carrying the session cookie `response` set.
    pub fn with_cookie_from(self, response: &TestResponse) -> TestApp {
        let cookie = response
            .header("set-cookie")
            .and_then(|set_cookie| set_cookie.split(';').next())
            .map(str::to_string);
        TestApp { cookie, ..self }
    }

    pub async fn get(&self, path: &str) -> TestResponse {
        self.send(Request::get(path), Body::empty()).await
    }

    /// `GET` as htmx sends it.
    pub async fn htmx_get(&self, path: &str) -> TestResponse {
        self.send(
            Request::get(path).header("HX-Request", "true"),
            Body::empty(),
        )
        .await
    }

    /// Any method, sent from this site's own page with no body.
    pub async fn request(&self, method: &str, path: &str) -> TestResponse {
        self.send_form(method, path, &[] as &[(&str, &str)], &[])
            .await
    }

    /// A form posted from this site's own page. The fields are name and value pairs:
    /// `&[("name", "Back squat")]`, or `(&str, String)` pairs.
    pub async fn post_form(&self, path: &str, fields: &[(&str, impl AsRef<str>)]) -> TestResponse {
        self.send_form("POST", path, fields, &[]).await
    }

    /// A form sent by htmx from this site's own page, with any method.
    pub async fn htmx_form(
        &self,
        method: &str,
        path: &str,
        fields: &[(&str, impl AsRef<str>)],
    ) -> TestResponse {
        self.send_form(method, path, fields, &[("HX-Request", "true")])
            .await
    }

    /// A form sent with any method from another site's page, as a forged request is: the
    /// cross-origin guard must refuse it.
    ///
    /// Example: `app.form_from_another_site("POST", "/projects", &form).await.status` is 403.
    pub async fn form_from_another_site(
        &self,
        method: &str,
        path: &str,
        fields: &[(&str, impl AsRef<str>)],
    ) -> TestResponse {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header("Sec-Fetch-Site", "cross-site");
        self.send(request, Body::from(form_body(fields))).await
    }

    async fn send_form(
        &self,
        method: &str,
        path: &str,
        fields: &[(&str, impl AsRef<str>)],
        headers: &[(&str, &str)],
    ) -> TestResponse {
        let request = headers.iter().fold(
            Request::builder()
                .method(method)
                .uri(path)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .header("Sec-Fetch-Site", "same-origin"),
            |request, (name, value)| request.header(*name, *value),
        );
        self.send(request, Body::from(form_body(fields))).await
    }

    /// Sends one request through the whole app, with the session cookie when signed in.
    pub async fn send(&self, request: axum::http::request::Builder, body: Body) -> TestResponse {
        let request = match &self.cookie {
            Some(cookie) => request.header(header::COOKIE, cookie),
            None => request,
        };
        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        TestResponse {
            status,
            headers,
            body: String::from_utf8_lossy(&bytes).into_owned(),
        }
    }
}

/// A user saved straight to the database (no session), for use case and repository tests.
pub async fn a_user(pool: &SqlitePool) -> User {
    a_user_called(pool, "someone@example.test").await
}

/// A user with this email, saved straight to the database: a second person for the tests that
/// check one person cannot reach another's rows.
pub async fn a_user_called(pool: &SqlitePool, email: &str) -> User {
    let email = Email::parse(email).unwrap();
    let user = User::new(
        email,
        password::hash(PASSWORD).unwrap(),
        FixedClock::default().0,
    );
    SqliteUserRepo::new(pool.clone())
        .insert(&user)
        .await
        .unwrap();
    user
}

/// Stores a row that names the row `id` of `table` and does not go with it (no `ON DELETE
/// CASCADE`): the row a test of a refused delete needs. Its table, `rows_naming_<table>`, is
/// made the first time.
///
/// Example: after `a_row_naming(&pool, "projects", &project.id.to_string())`, deleting that
/// project is `RepoError::InUse`.
pub async fn a_row_naming(pool: &SqlitePool, table: &str, id: &str) {
    let holder = format!("rows_naming_{table}");
    let create = format!(
        "CREATE TABLE IF NOT EXISTS {holder} (named_id TEXT NOT NULL REFERENCES {table} (id))"
    );
    let insert = format!("INSERT INTO {holder} (named_id) VALUES (?)");
    // The names are the test's own, never a person's input.
    sqlx::query(sqlx::AssertSqlSafe(create))
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(sqlx::AssertSqlSafe(insert))
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}

/// A text no other call returns (`Sample 1`, `Sample 2`, …), so sample rows never clash on a
/// column that must be unique.
pub fn sample_text() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("Sample {}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// A whole number no other call returns (1, 2, …): the sample of a unique number field.
pub fn sample_number() -> i64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    i64::try_from(NEXT.fetch_add(1, Ordering::Relaxed)).unwrap_or(i64::MAX)
}

/// A day no other call returns, counting back from 2026-11-27: the sample of a unique date
/// field.
///
/// Example: the first call gives 2026-11-26, the next 2026-11-25.
pub fn sample_day() -> time::Date {
    time::macros::date!(2026 - 11 - 27) - time::Duration::days(sample_number())
}

/// `path` with each `{name}` part replaced by a fresh id (a UUIDv7): the address a browser would
/// ask for, when a route's path names a row.
///
/// Example: `fill_path("/projects/{id}")` is like `/projects/0192f0c1-7c2e-7d3a-9b1e-4f5a6b7c8d9e`,
/// an id no row has, so that route answers 404 until a test stores a row and asks for its own id.
pub fn fill_path(path: &str) -> String {
    let after_first_part = path
        .split_once('{')
        .and_then(|(before, rest)| Some((before, rest.split_once('}')?.1)));
    match after_first_part {
        Some((before, after)) => format!("{before}{}{}", uuid::Uuid::now_v7(), fill_path(after)),
        None => path.to_string(),
    }
}

/// `form` with `name`'s value replaced by `value`: a good form made bad in one field.
///
/// Example: `with_field(form, "points", "x")` sends `points=x` and every other field as it was.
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

/// `a=1&b=x%20y`: the fields percent-encoded as a browser encodes a form.
fn form_body(fields: &[(&str, impl AsRef<str>)]) -> String {
    fields
        .iter()
        .map(|(name, value)| {
            let value = value.as_ref();
            format!("{}={}", percent_encoded(name), percent_encoded(value))
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn percent_encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[path = "test_test.rs"]
mod tests;
