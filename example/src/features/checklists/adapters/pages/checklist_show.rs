//! The page of one checklist: its values, its parts laid out.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::checklists::domain::checklist::*;
#[allow(
    unused_imports,
    reason = "a root whose forms name no other root has no select"
)]
use crate::shared::form::Choices;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/checklists/adapters/pages/checklist_show.html")]
pub struct ChecklistShowPage {
    pub layout: Layout,
    pub checklist: Checklist,
    /// The choices of each `<select>` of its forms.
    pub options: ChecklistOptions,
}

/// The choices of each `<select>` of the checklist forms, named `<form>_<field>`: the rows of the
/// root a reference points at that the person may choose.
#[derive(Debug, Clone, Default)]
pub struct ChecklistOptions {}
