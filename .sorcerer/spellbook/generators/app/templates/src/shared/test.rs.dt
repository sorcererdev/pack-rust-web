//! The test harness: the whole app over a fresh in-memory database, driven request by request.
//! `#![cfg(test)]` keeps it out of the server.
#![cfg(test)]

use std::sync::Arc;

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
use crate::features::accounts::domain::user::User;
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
        }
    }

    /// This app, signed in as a new account made through the sign-up form.
    pub async fn signed_up_as(self, email: &str) -> TestApp {
        let response = self
            .post_form("/sign-up", &[("email", email), ("password", PASSWORD)])
            .await;
        assert_eq!(response.status, 303, "sign-up failed: {}", response.body);
        self.with_cookie_from(&response)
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
        self.send_form(method, path, &[], &[]).await
    }

    /// A form posted from this site's own page.
    pub async fn post_form(&self, path: &str, fields: &[(&str, &str)]) -> TestResponse {
        self.send_form("POST", path, fields, &[]).await
    }

    /// A form sent by htmx from this site's own page, with any method.
    pub async fn htmx_form(
        &self,
        method: &str,
        path: &str,
        fields: &[(&str, &str)],
    ) -> TestResponse {
        self.send_form(method, path, fields, &[("HX-Request", "true")])
            .await
    }

    async fn send_form(
        &self,
        method: &str,
        path: &str,
        fields: &[(&str, &str)],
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
    let email = Email::parse("someone@example.test").unwrap();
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

/// `a=1&b=x%20y`: the fields percent-encoded as a browser encodes a form.
fn form_body(fields: &[(&str, &str)]) -> String {
    fields
        .iter()
        .map(|(name, value)| format!("{}={}", percent_encoded(name), percent_encoded(value)))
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
