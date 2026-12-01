//! The note pages: the list, the new page, each note's page, its edit page and the forms that change it.
//! Each handler calls one use case, never a repository.

use axum::Router;
use axum::extract::Form;
use axum::extract::Path;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::response::Redirect;
use axum::response::Response;
use axum::routing::get;
use axum::routing::post;
use serde::Deserialize;

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::notes::adapters::pages::note_edit::NoteEditPage;
use crate::features::notes::adapters::pages::note_new::NoteNewPage;
use crate::features::notes::adapters::pages::note_show::NoteProblem;
use crate::features::notes::adapters::pages::note_show::{NoteOptions, NoteShowPage};
use crate::features::notes::adapters::pages::notes_index::NotesIndexPage;
use crate::features::notes::domain::note::*;
use crate::features::notes::usecases::clear_note::{ClearNoteError, ClearNoteInput, clear_note};
use crate::features::notes::usecases::create_note::{
    CreateNoteError, CreateNoteInput, create_note,
};
use crate::features::notes::usecases::delete_note::{DeleteNoteError, delete_note};
use crate::features::notes::usecases::find_note::{FindNoteError, find_note};
use crate::features::notes::usecases::list_notes::list_notes;
use crate::features::notes::usecases::relink_note::{
    RelinkNoteError, RelinkNoteInput, relink_note,
};
use crate::features::notes::usecases::tidy_note::{TidyNoteError, TidyNoteInput, tidy_note};
use crate::features::notes::usecases::update_note::{
    UpdateNoteError, UpdateNoteInput, update_note,
};
use crate::shared::aggregate_pages;
use crate::shared::error::AppError;
use crate::shared::form::{self, FieldErrors};
use crate::shared::layout::Layout;

#[cfg(test)]
#[path = "note_routes_test.rs"]
mod tests;

/// The note routes, which the feature's router merges.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/notes", get(show_notes).post(add_note))
        .route("/notes/new", get(new_note))
        .route(
            "/notes/{id}",
            get(show_note).put(save_note).delete(remove_note),
        )
        .route("/notes/{id}/edit", get(edit_note))
        .route("/notes/{id}/clear", post(send_clear))
        .route("/notes/{id}/tidy", post(send_tidy))
        .route("/notes/{id}/relink", post(send_relink))
}

/// `GET /notes`: the person's notes, newest first, each linking to its page.
async fn show_notes(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let rows = list_notes(&*state.note_repo, &user.id).await?;
    Ok(NotesIndexPage { layout, rows }.into_response())
}

/// `GET /notes/{id}`: the note's page; `404` when there is none, or it is another person's.
async fn show_note(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<NoteId>,
) -> Result<Response, AppError> {
    let note = find_note(&*state.note_repo, &user.id, &id).await?;
    let page = note_page(&state, &user, layout, note, None).await?;
    Ok(page.into_response())
}

/// The page of `note`, with `problem` by the form it is about when a form was refused.
/// The one place the page is put together.
async fn note_page(
    state: &AppState,
    user: &CurrentUser,
    layout: Layout,
    note: Note,
    problem: Option<NoteProblem>,
) -> Result<NoteShowPage, AppError> {
    let options = note_options(state, user).await?;
    Ok(NoteShowPage {
        layout,
        note,
        options,
        problem,
    })
}

/// The choices of each `<select>` on the pages, one list per reference to another root: the
/// person's own rows, or every row of a shared root.
#[allow(
    unused_variables,
    reason = "a root whose forms name no other root reads no list"
)]
async fn note_options(state: &AppState, user: &CurrentUser) -> Result<NoteOptions, AppError> {
    Ok(NoteOptions {
        create_list: choices(
            crate::features::todos::usecases::list_todo_lists::list_todo_lists(
                &*state.todo_list_repo,
                &user.id,
            )
            .await?,
            |row| row.id(),
            crate::features::todos::usecases::list_todo_lists::label,
        ),
        relink_list: choices(
            crate::features::todos::usecases::list_todo_lists::list_todo_lists(
                &*state.todo_list_repo,
                &user.id,
            )
            .await?,
            |row| row.id(),
            crate::features::todos::usecases::list_todo_lists::label,
        ),
    })
}

/// The options of a `<select>` over `rows`: each sends its id and shows its label.
#[allow(
    dead_code,
    reason = "a root whose forms name no other root has no select"
)]
fn choices<T, Id: std::fmt::Display>(
    rows: Vec<T>,
    id: impl Fn(&T) -> Id,
    label: impl Fn(&T) -> String,
) -> crate::shared::form::Choices {
    crate::shared::form::Choices::new(rows.iter().map(|row| (id(row), label(row))))
}

/// `GET /notes/new`: the blank form that adds a note; Cancel goes back to the list.
async fn new_note(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let options = note_options(&state, &user).await?;
    let page = NoteNewPage {
        layout,
        form: CreateNoteForm::default(),
        problem: NoteProblem::default(),
        options,
    };
    Ok(page.into_response())
}

/// `POST /notes`: makes the note and goes to its page (`303`). A form that does
/// not read, names a row that is not the person's, or that the note refuses comes back as
/// the new page with its values and the messages, `422`.
async fn add_note(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Form(form): Form<CreateNoteForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => NoteProblem::invalid("create", errors),
        Ok(input) => {
            match create_note(&*state.note_repo, &*state.todo_list_repo, &user.id, input).await {
                Ok(id) => return Ok(Redirect::to(&format!("/notes/{id}")).into_response()),
                Err(CreateNoteError::NotYours { field }) => NoteProblem::not_yours("create", field),
                Err(CreateNoteError::Repo(error)) => return Err(error.into()),
            }
        }
    };
    let options = note_options(&state, &user).await?;
    let page = NoteNewPage {
        layout,
        form,
        problem,
        options,
    };
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// The new page's form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CreateNoteForm {
    pub text: String,
    pub list: String,
}

impl CreateNoteForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<CreateNoteInput, FieldErrors> {
        let problems = FieldErrors::from_problems([
            ("text", form::text(&self.text).err()),
            (
                "list",
                form::id::<crate::features::todos::domain::todo_list::TodoListId>(&self.list).err(),
            ),
        ]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<CreateNoteInput> {
        Some(CreateNoteInput {
            text: form::text(&self.text).ok()?,
            list: form::id::<crate::features::todos::domain::todo_list::TodoListId>(&self.list)
                .ok()?,
        })
    }
}

/// `GET /notes/{id}/edit`: the form filled in; Cancel goes back to the note's page.
/// `404` when there is none, or it is another person's.
async fn edit_note(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<NoteId>,
) -> Result<Response, AppError> {
    let note = find_note(&*state.note_repo, &user.id, &id).await?;
    let options = note_options(&state, &user).await?;
    let page = NoteEditPage {
        layout,
        id,
        form: UpdateNoteForm::from(&note),
        problem: NoteProblem::default(),
        options,
    };
    Ok(page.into_response())
}

/// `PUT /notes/{id}`, sent by htmx from the edit page: saves the changes and answers `200`
/// with `HX-Redirect` to the note's page. A form that does not read, names a row that is not
/// the person's, or that the note refuses comes back as the edit page, `422`; `404` when
/// there is none, or it is another person's.
async fn save_note(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<NoteId>,
    Form(form): Form<UpdateNoteForm>,
) -> Result<Response, AppError> {
    // Another person's id, or a missing one, is 404 before the form is read.
    find_note(&*state.note_repo, &user.id, &id).await?;
    let problem = match form.input() {
        Err(errors) => NoteProblem::invalid("update", errors),
        Ok(input) => match update_note(&*state.note_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(aggregate_pages::navigate_to(&format!("/notes/{id}"))),
            Err(UpdateNoteError::NotFound) => return Err(AppError::NotFound),
            Err(UpdateNoteError::NotYours { field }) => NoteProblem::not_yours("update", field),
            Err(UpdateNoteError::Refused(refused)) => {
                NoteProblem::refused("update", update_refusal_text(&refused))
            }
            Err(UpdateNoteError::Repo(error)) => return Err(error.into()),
        },
    };
    let options = note_options(&state, &user).await?;
    let page = NoteEditPage {
        layout,
        id,
        form,
        problem,
        options,
    };
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// What the note said when it refused, as a sentence the page shows by the form.
fn update_refusal_text(error: &NoteError) -> String {
    match error {
        NoteError::SameList => "Same list.",
        NoteError::TooLong { .. } => "Too long.",
    }
    .to_string()
}

/// The edit page's form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UpdateNoteForm {
    pub text: String,
}

impl UpdateNoteForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<UpdateNoteInput, FieldErrors> {
        let problems = FieldErrors::from_problems([("text", form::text(&self.text).err())]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<UpdateNoteInput> {
        Some(UpdateNoteInput {
            text: form::text(&self.text).ok()?,
        })
    }
}

impl From<&Note> for UpdateNoteForm {
    /// The form filled in with the stored note: where editing starts.
    fn from(note: &Note) -> UpdateNoteForm {
        UpdateNoteForm {
            text: form::shown(&note.text()),
        }
    }
}

/// `DELETE /notes/{id}`, sent by htmx from the note's page: removes it and answers
/// `200` with `HX-Redirect` to the list. One that other rows still point at stays, and its page
/// comes back with the reason, `409`; `404` when there is none, or it is another person's.
async fn remove_note(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<NoteId>,
) -> Result<Response, AppError> {
    match delete_note(&*state.note_repo, &user.id, &id).await {
        Ok(()) => Ok(aggregate_pages::navigate_to("/notes")),
        Err(DeleteNoteError::NotFound) => Err(AppError::NotFound),
        Err(DeleteNoteError::InUse(_)) => {
            let note = find_note(&*state.note_repo, &user.id, &id).await?;
            let problem = NoteProblem::in_use();
            let page = note_page(&state, &user, layout, note, Some(problem)).await?;
            Ok((StatusCode::CONFLICT, page).into_response())
        }
        Err(DeleteNoteError::Repo(error)) => Err(error.into()),
    }
}

/// `POST /notes/{id}/clear`: calls `clear` on the note and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// note refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_clear(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<NoteId>,
    Form(form): Form<ClearNoteForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => NoteProblem::invalid("clear", errors),
        Ok(input) => match clear_note(&*state.note_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(Redirect::to(&format!("/notes/{id}")).into_response()),
            Err(ClearNoteError::NotFound) => return Err(AppError::NotFound),
            Err(ClearNoteError::NotYours { field }) => NoteProblem::not_yours("clear", field),
            Err(ClearNoteError::Repo(error)) => return Err(error.into()),
        },
    };
    let note = find_note(&*state.note_repo, &user.id, &id).await?;
    let page = note_page(&state, &user, layout, note, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// The `clear` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ClearNoteForm {}

impl ClearNoteForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<ClearNoteInput, FieldErrors> {
        let problems = FieldErrors::from_problems([]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<ClearNoteInput> {
        Some(ClearNoteInput {})
    }
}

/// `POST /notes/{id}/tidy`: calls `tidy` on the note and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// note refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_tidy(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<NoteId>,
    Form(form): Form<TidyNoteForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => NoteProblem::invalid("tidy", errors),
        Ok(input) => match tidy_note(&*state.note_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(Redirect::to(&format!("/notes/{id}")).into_response()),
            Err(TidyNoteError::NotFound) => return Err(AppError::NotFound),
            Err(TidyNoteError::NotYours { field }) => NoteProblem::not_yours("tidy", field),
            Err(TidyNoteError::Refused(refused)) => {
                NoteProblem::refused("tidy", tidy_refusal_text(&refused))
            }
            Err(TidyNoteError::Repo(error)) => return Err(error.into()),
        },
    };
    let note = find_note(&*state.note_repo, &user.id, &id).await?;
    let page = note_page(&state, &user, layout, note, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// What the note said when it refused, as a sentence the page shows by the form.
fn tidy_refusal_text(error: &NoteError) -> String {
    match error {
        NoteError::SameList => "Same list.",
        NoteError::TooLong { .. } => "Too long.",
    }
    .to_string()
}

/// The `tidy` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TidyNoteForm {
    pub shout: String,
    pub suffix: String,
}

impl TidyNoteForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<TidyNoteInput, FieldErrors> {
        let problems = FieldErrors::from_problems([
            ("shout", form::boolean(&self.shout).err()),
            ("suffix", form::optional(&self.suffix, form::text).err()),
        ]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<TidyNoteInput> {
        Some(TidyNoteInput {
            shout: form::boolean(&self.shout).ok()?,
            suffix: form::optional(&self.suffix, form::text).ok()?,
        })
    }
}

/// `POST /notes/{id}/relink`: calls `relink` on the note and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// note refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_relink(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<NoteId>,
    Form(form): Form<RelinkNoteForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => NoteProblem::invalid("relink", errors),
        Ok(input) => match relink_note(
            &*state.note_repo,
            &*state.todo_list_repo,
            &user.id,
            &id,
            input,
        )
        .await
        {
            Ok(()) => return Ok(Redirect::to(&format!("/notes/{id}")).into_response()),
            Err(RelinkNoteError::NotFound) => return Err(AppError::NotFound),
            Err(RelinkNoteError::NotYours { field }) => NoteProblem::not_yours("relink", field),
            Err(RelinkNoteError::Refused(refused)) => {
                NoteProblem::refused("relink", relink_refusal_text(&refused))
            }
            Err(RelinkNoteError::Repo(error)) => return Err(error.into()),
        },
    };
    let note = find_note(&*state.note_repo, &user.id, &id).await?;
    let page = note_page(&state, &user, layout, note, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// What the note said when it refused, as a sentence the page shows by the form.
fn relink_refusal_text(error: &NoteError) -> String {
    match error {
        NoteError::SameList => "Same list.",
        NoteError::TooLong { .. } => "Too long.",
    }
    .to_string()
}

/// The `relink` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RelinkNoteForm {
    pub list: String,
}

impl RelinkNoteForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<RelinkNoteInput, FieldErrors> {
        let problems = FieldErrors::from_problems([(
            "list",
            form::id::<crate::features::todos::domain::todo_list::TodoListId>(&self.list).err(),
        )]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<RelinkNoteInput> {
        Some(RelinkNoteInput {
            list: form::id::<crate::features::todos::domain::todo_list::TodoListId>(&self.list)
                .ok()?,
        })
    }
}

impl From<FindNoteError> for AppError {
    fn from(error: FindNoteError) -> AppError {
        match error {
            FindNoteError::NotFound => AppError::NotFound,
            FindNoteError::Repo(error) => error.into(),
        }
    }
}
