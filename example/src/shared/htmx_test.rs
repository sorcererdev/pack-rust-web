use super::*;

#[test]
fn a_path_on_this_site_is_followed() {
    assert_eq!(local_path("/ok"), Some("/ok"));
    assert_eq!(local_path("/projects/7?page=2"), Some("/projects/7?page=2"));
}

#[test]
fn a_path_to_another_site_is_refused() {
    assert_eq!(local_path("//evil.com"), None);
    assert_eq!(local_path("/\\evil.com"), None);
    assert_eq!(local_path("https://x"), None);
    assert_eq!(local_path("evil.com"), None);
}

/// A form field arrives decoded: `/%2F%2Fevil` in the body is `///evil` here. Still encoded, it
/// is refused as well.
#[test]
fn an_encoded_slash_is_refused_decoded_or_not() {
    assert_eq!(local_path("///evil"), None);
    assert_eq!(local_path("/%2F%2Fevil"), None);
    assert_eq!(local_path("/%5cevil"), None);
}

#[test]
fn an_empty_path_or_a_control_character_is_refused() {
    assert_eq!(local_path(""), None);
    assert_eq!(local_path("/ok\r\nSet-Cookie: x"), None);
}

#[test]
fn a_redirect_without_htmx_is_a_see_other_to_the_path() {
    let response = redirect(HxRequest::FullPage, "/tasks");

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(response.headers()[header::LOCATION], "/tasks");
}

#[test]
fn navigating_is_a_200_with_hx_redirect() {
    let response = navigate_to("/tasks/7");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["HX-Redirect"], "/tasks/7");
}
