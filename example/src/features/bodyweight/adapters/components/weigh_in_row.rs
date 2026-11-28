//! The weigh in row component: one weigh in as a table row, an htmx fragment,
//! never a whole page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::bodyweight::adapters::components::weigh_in_form::WeighInFormOptions;
use crate::features::bodyweight::domain::weigh_in::WeighIn;

/// The field is named like the index page's loop variable, so the page includes the same
/// template once per row.
#[derive(Template, WebTemplate)]
#[template(path = "features/bodyweight/adapters/components/weigh_in_row.html")]
pub struct WeighInRow {
    pub weigh_in: WeighIn,
    /// The form's choices, which name the rows its references point at.
    pub options: WeighInFormOptions,
}
