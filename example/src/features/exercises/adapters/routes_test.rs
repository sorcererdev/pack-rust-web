use crate::shared::test::TestApp;

/// axum refuses two handlers for the same method and path when the router is built, so building
/// it is the test.
#[tokio::test]
async fn its_routes_do_not_overlap() {
    let _routes = super::routes();
    let _app = TestApp::new().await;
}

#[tokio::test]
async fn show_exercises_answers() {
    let app = TestApp::new()
        .await
        .signed_up_as("someone@example.test")
        .await;

    let response = app.request("GET", "/exercises").await;

    assert!(
        response.status < 400,
        "{} {}",
        response.status,
        response.body
    );
}

#[tokio::test]
async fn add_exercise_answers() {
    let app = TestApp::new()
        .await
        .signed_up_as("someone@example.test")
        .await;

    let response = app.post_form("/exercises", &[("name", "Back squat")]).await;

    assert_eq!(response.status, 303);
    assert!(app.get("/exercises").await.body.contains("Back squat"));
}

#[tokio::test]
async fn htmx_gets_the_new_row() {
    let app = TestApp::new()
        .await
        .signed_up_as("someone@example.test")
        .await;

    let response = app
        .htmx_form("POST", "/exercises", &[("name", "Pull-up")])
        .await;

    assert_eq!(response.status, 200);
    assert!(
        response.body.contains("<td>Pull-up</td>"),
        "{}",
        response.body
    );
    assert!(
        !response.body.contains("<html"),
        "a component, not a page: {}",
        response.body
    );
}

#[tokio::test]
async fn an_empty_name_comes_back_with_its_message() {
    let app = TestApp::new()
        .await
        .signed_up_as("someone@example.test")
        .await;

    let response = app.post_form("/exercises", &[("name", " ")]).await;

    assert_eq!(response.status, 422);
    assert!(
        response.body.contains("Give the exercise a name"),
        "{}",
        response.body
    );
}

#[tokio::test]
async fn each_person_sees_only_their_own_exercises() {
    let ana = TestApp::new().await.signed_up_as("ana@example.test").await;
    ana.post_form("/exercises", &[("name", "Back squat")]).await;
    let ben = ana.signed_up_as("ben@example.test").await;

    assert!(!ben.get("/exercises").await.body.contains("Back squat"));
}

#[tokio::test]
async fn strangers_are_sent_to_log_in() {
    let response = TestApp::new().await.get("/exercises").await;

    assert_eq!(response.header("location"), Some("/log-in"));
}
