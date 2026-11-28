use crate::shared::test::{PASSWORD, TestApp};

const ANA: &str = "ana@example.test";

#[tokio::test]
async fn the_sign_up_form_renders() {
    let response = TestApp::new().await.get("/sign-up").await;

    assert_eq!(response.status, 200);
    assert!(
        response.body.contains(r#"name="email""#),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn signing_up_starts_a_session_and_goes_home() {
    let app = TestApp::new().await;

    let response = app
        .post_form("/sign-up", &[("email", ANA), ("password", PASSWORD)])
        .await;

    assert_eq!(response.status, 303);
    assert_eq!(response.header("location"), Some("/"));
    let home = app.with_cookie_from(&response).get("/").await;
    assert!(home.body.contains(ANA), "{}", home.body);
    assert!(home.body.contains("Your account is ready"), "{}", home.body);
}

#[tokio::test]
async fn a_bad_sign_up_comes_back_with_its_problems() {
    let app = TestApp::new().await;

    let response = app
        .post_form("/sign-up", &[("email", "ana"), ("password", "short")])
        .await;

    assert_eq!(response.status, 422);
    assert!(
        response.body.contains("Enter an email address"),
        "{}",
        response.body
    );
    assert!(
        response.body.contains("at least 10 characters"),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn a_taken_email_comes_back_with_a_message() {
    let app = TestApp::new().await.signed_up_as(ANA).await;

    let response = app
        .post_form("/sign-up", &[("email", ANA), ("password", PASSWORD)])
        .await;

    assert_eq!(response.status, 422);
    assert!(
        response.body.contains("already has an account"),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn logging_in_with_the_right_password_starts_a_session() {
    let app = TestApp::new().await;
    app.post_form("/sign-up", &[("email", ANA), ("password", PASSWORD)])
        .await;

    let response = app
        .post_form("/log-in", &[("email", ANA), ("password", PASSWORD)])
        .await;

    assert_eq!(response.status, 303);
    let account = app.with_cookie_from(&response).get("/account").await;
    assert_eq!(account.status, 200);
    assert!(account.body.contains(ANA), "{}", account.body);
}

#[tokio::test]
async fn a_wrong_password_comes_back_with_one_message() {
    let app = TestApp::new().await;
    app.post_form("/sign-up", &[("email", ANA), ("password", PASSWORD)])
        .await;

    let response = app
        .post_form(
            "/log-in",
            &[("email", ANA), ("password", "not the password")],
        )
        .await;

    assert_eq!(response.status, 422);
    assert!(
        response.body.contains("do not match an account"),
        "{}",
        response.body
    );
    assert!(response.header("set-cookie").is_none());
}

#[tokio::test]
async fn logging_out_ends_the_session() {
    let app = TestApp::new().await.signed_up_as(ANA).await;

    let response = app.request("POST", "/log-out").await;

    assert_eq!(response.status, 303);
    assert_eq!(app.get("/account").await.status, 303);
}

#[tokio::test]
async fn a_protected_page_sends_strangers_to_log_in() {
    let response = TestApp::new().await.get("/account").await;

    assert_eq!(response.status, 303);
    assert_eq!(response.header("location"), Some("/log-in"));
}

#[tokio::test]
async fn htmx_is_sent_to_log_in_with_hx_redirect() {
    let response = TestApp::new().await.htmx_get("/account").await;

    assert_eq!(response.header("hx-redirect"), Some("/log-in"));
}

#[tokio::test]
async fn a_get_never_logs_anyone_out() {
    let app = TestApp::new().await.signed_up_as(ANA).await;

    let response = app.get("/log-out").await;

    assert_eq!(response.status, 405);
    assert_eq!(app.get("/account").await.status, 200);
}

#[tokio::test]
async fn a_cross_site_log_out_is_refused() {
    let app = TestApp::new().await.signed_up_as(ANA).await;
    let request = axum::http::Request::post("/log-out").header("Sec-Fetch-Site", "cross-site");

    let response = app.send(request, axum::body::Body::empty()).await;

    assert_eq!(response.status, 403);
    assert_eq!(app.get("/account").await.status, 200);
}
