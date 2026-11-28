//! The sign-up page and the form it sends.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/accounts/adapters/pages/sign_up.html")]
pub struct SignUpPage {
    pub layout: Layout,
    pub form: SignUpForm,
    pub errors: FieldErrors,
}

/// The fields as typed. The password is never sent back to the browser.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SignUpForm {
    pub email: String,
    pub password: String,
}
