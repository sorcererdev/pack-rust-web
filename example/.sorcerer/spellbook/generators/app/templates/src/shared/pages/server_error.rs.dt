//! The page for an error the app could not handle (the reason is in the server's log).

use askama::Template;
use askama_web::WebTemplate;

use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "shared/pages/server_error.html")]
pub struct ServerErrorPage {
    pub layout: Layout,
}
