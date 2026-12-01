//! The page of one tag: its values, its parts laid out.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::tags::domain::tag::*;
#[allow(
    unused_imports,
    reason = "a root whose forms name no other root has no select"
)]
use crate::shared::form::Choices;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/tags/adapters/pages/tag_show.html")]
pub struct TagShowPage {
    pub layout: Layout,
    pub tag: Tag,
    /// The choices of each `<select>` of its forms.
    pub options: TagOptions,
}

/// The choices of each `<select>` of the tag forms, named `<form>_<field>`: the rows of the
/// root a reference points at that the person may choose.
#[derive(Debug, Clone, Default)]
pub struct TagOptions {}
