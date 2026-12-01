//! The page of one note: its values, its parts laid out, and the forms that change it.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::notes::domain::note::*;
#[allow(
    unused_imports,
    reason = "a root whose forms name no other root has no select"
)]
use crate::shared::form::Choices;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/notes/adapters/pages/note_show.html")]
pub struct NoteShowPage {
    pub layout: Layout,
    pub note: Note,
    /// The choices of each `<select>` of its forms.
    pub options: NoteOptions,
    /// Why the last form sent from this page was refused; none on a plain visit.
    pub problem: Option<NoteProblem>,
}

impl NoteShowPage {
    /// The messages of the form named `form` (a method's name, or `delete`) after it was
    /// refused; none for every other form.
    pub fn errors_for(&self, form: &str) -> FieldErrors {
        self.problem
            .as_ref()
            .filter(|problem| problem.form == form)
            .map(|problem| problem.errors.clone())
            .unwrap_or_default()
    }

    /// What the note said when it refused the form named `form`; empty for every other form.
    pub fn refusal_for(&self, form: &str) -> String {
        self.problem
            .as_ref()
            .filter(|problem| problem.form == form)
            .map(|problem| problem.refused.clone())
            .unwrap_or_default()
    }
}

/// The choices of each `<select>` of the note forms, named `<form>_<field>`: the rows of the
/// root a reference points at that the person may choose.
#[derive(Debug, Clone, Default)]
pub struct NoteOptions {
    pub create_list: Choices,
    pub relink_list: Choices,
}

/// Why a form was refused: which form (`create`, `update`, `delete` or a method's name), the
/// messages of its fields, and what the note said when it refused it.
#[derive(Debug, Clone, Default)]
pub struct NoteProblem {
    pub form: &'static str,
    pub errors: FieldErrors,
    pub refused: String,
}

impl NoteProblem {
    /// Fields that did not read, each with its message.
    pub fn invalid(form: &'static str, errors: FieldErrors) -> NoteProblem {
        NoteProblem {
            form,
            errors,
            ..NoteProblem::default()
        }
    }

    /// A reference to a row that is not the person's own, or to no row at all.
    pub fn not_yours(form: &'static str, field: &'static str) -> NoteProblem {
        let errors = FieldErrors::default().with(field, crate::shared::form::NOT_YOURS);
        NoteProblem::invalid(form, errors)
    }

    /// The note refused: its error, as it names itself.
    ///
    /// Example: `refused("relink", &NoteError::SameList)` shows `SameList` by the relink form.
    pub fn refused(form: &'static str, refused: &impl std::fmt::Debug) -> NoteProblem {
        NoteProblem {
            form,
            refused: format!("{refused:?}"),
            ..NoteProblem::default()
        }
    }

    /// A delete the database refused while other rows point at the note.
    pub fn in_use() -> NoteProblem {
        NoteProblem {
            form: "delete",
            refused: in_use_text().to_string(),
            ..NoteProblem::default()
        }
    }
}

/// Why a note was not deleted.
fn in_use_text() -> &'static str {
    "Other rows still point at this note, so it was not deleted. Remove them first."
}
