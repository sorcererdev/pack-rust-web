//! The set row component: one set as a table row, an htmx fragment,
//! never a whole page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::workouts::adapters::components::set_form::SetFormOptions;
use crate::features::workouts::domain::set::Set;

/// The field is named like the index page's loop variable, so the page includes the same
/// template once per row.
#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/components/set_row.html")]
pub struct SetRow {
    pub set: Set,
    /// The form's choices, which name the rows its references point at.
    pub options: SetFormOptions,
}
