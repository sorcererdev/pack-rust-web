use crate::shared::test::TestApp;

#[tokio::test]
async fn the_home_page_names_the_app() {
    let app = TestApp::new().await;

    let response = app.get("/").await;

    assert_eq!(response.status, 200);
    assert!(response.body.contains("Todo"), "{}", response.body);
}

#[tokio::test]
async fn the_vendored_files_are_served() {
    let app = TestApp::new().await;

    assert_eq!(app.get("/static/vendor/al/al.css").await.status, 200);
    assert_eq!(
        app.get("/static/vendor/htmx-4.0.2.min.js").await.status,
        200
    );
}

#[tokio::test]
async fn an_unknown_path_is_the_not_found_page() {
    let app = TestApp::new().await;

    let response = app.get("/nope").await;

    assert_eq!(response.status, 404);
    assert!(response.body.contains("Not found"), "{}", response.body);
}
