//! The account page: who you are signed in as.

use askama::Template;
use askama_web::WebTemplate;

use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/accounts/adapters/pages/account.html")]
pub struct AccountPage {
    pub layout: Layout,
    pub email: String,
}
