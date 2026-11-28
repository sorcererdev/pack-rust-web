//! The home page.

use askama::Template;
use askama_web::WebTemplate;

use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "shared/pages/home.html")]
pub struct HomePage {
    pub layout: Layout,
}

/// `GET /`: the home page, for everyone.
pub async fn show(layout: Layout) -> HomePage {
    HomePage { layout }
}
