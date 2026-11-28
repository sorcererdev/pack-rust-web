use super::*;

#[test]
fn an_address_is_trimmed_and_lower_cased() {
    assert_eq!(
        Email::parse("  Ana@Example.TEST ").unwrap().as_str(),
        "ana@example.test"
    );
}

#[test]
fn text_that_is_not_an_address_is_an_error_on_the_email_field() {
    for text in [
        "",
        "ana",
        "ana@",
        "@example.test",
        "ana@example",
        "ana@.test",
        "a na@example.test",
    ] {
        let errors = Email::parse(text).unwrap_err();
        assert_eq!(errors.for_field("email").len(), 1, "{text:?}");
    }
}
