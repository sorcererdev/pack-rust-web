//! The list of the person's notes, each linking to its page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::notes::domain::note::Note;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/notes/adapters/pages/notes_index.html")]
pub struct NotesIndexPage {
    pub layout: Layout,
    /// Newest first.
    pub rows: Vec<Note>,
}
