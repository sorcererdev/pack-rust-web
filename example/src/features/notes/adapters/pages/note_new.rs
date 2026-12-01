//! The page that makes a new note: a plain form posted to `/notes`.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::notes::adapters::note_routes::CreateNoteForm;
use crate::features::notes::adapters::pages::note_show::{NoteOptions, NoteProblem};
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/notes/adapters/pages/note_new.html")]
pub struct NoteNewPage {
    pub layout: Layout,
    /// What was typed: blank at first, kept when the form comes back with its messages.
    pub form: CreateNoteForm,
    pub problem: NoteProblem,
    pub options: NoteOptions,
}
