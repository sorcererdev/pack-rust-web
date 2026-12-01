//! The page that edits a note: its form, sent by htmx as a `PUT` to the note's address.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::notes::adapters::note_routes::UpdateNoteForm;
use crate::features::notes::adapters::pages::note_show::{NoteOptions, NoteProblem};
use crate::features::notes::domain::note::NoteId;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/notes/adapters/pages/note_edit.html")]
pub struct NoteEditPage {
    pub layout: Layout,
    pub id: NoteId,
    /// The stored values at first, what was typed when the form comes back with its messages.
    pub form: UpdateNoteForm,
    pub problem: NoteProblem,
    pub options: NoteOptions,
}
