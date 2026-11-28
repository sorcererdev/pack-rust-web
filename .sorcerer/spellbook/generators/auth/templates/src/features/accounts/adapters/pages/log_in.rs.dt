//! The log-in page and the form it sends.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/accounts/adapters/pages/log_in.html")]
pub struct LogInPage {
    pub layout: Layout,
    pub form: LogInForm,
    /// Why the last try failed, said once for the whole form.
    pub problem: Option<String>,
}

/// The fields as typed. The password is never sent back to the browser.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct LogInForm {
    pub email: String,
    pub password: String,
}
