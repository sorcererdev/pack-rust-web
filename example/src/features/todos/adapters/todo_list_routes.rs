//! The todo list pages: the list, the new page, each todo list's page and the forms that change it.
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
use crate::features::todos::adapters::pages::todo_list_new::TodoListNewPage;
use crate::features::todos::adapters::pages::todo_list_show::TodoListProblem;
use crate::features::todos::adapters::pages::todo_list_show::{TodoListOptions, TodoListShowPage};
use crate::features::todos::adapters::pages::todo_lists_index::TodoListsIndexPage;
use crate::features::todos::domain::todo_list::*;
use crate::features::todos::usecases::add_item_todo_list::{
    AddItemTodoListError, AddItemTodoListInput, add_item_todo_list,
};
use crate::features::todos::usecases::create_todo_list::{
    CreateTodoListError, CreateTodoListInput, create_todo_list,
};
use crate::features::todos::usecases::delete_todo_list::{DeleteTodoListError, delete_todo_list};
use crate::features::todos::usecases::find_todo_list::{FindTodoListError, find_todo_list};
use crate::features::todos::usecases::list_todo_lists::list_todo_lists;
use crate::features::todos::usecases::tick_todo_list::{
    TickTodoListError, TickTodoListInput, tick_todo_list,
};
use crate::shared::aggregate_pages;
use crate::shared::error::AppError;
use crate::shared::form::{self, FieldErrors};
use crate::shared::layout::Layout;

#[cfg(test)]
#[path = "todo_list_routes_test.rs"]
mod tests;

/// The todo list routes, which the feature's router merges.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/todo_lists", get(show_todo_lists).post(add_todo_list))
        .route("/todo_lists/new", get(new_todo_list))
        .route(
            "/todo_lists/{id}",
            get(show_todo_list).delete(remove_todo_list),
        )
        .route("/todo_lists/{id}/add_item", post(send_add_item))
        .route("/todo_lists/{id}/tick", post(send_tick))
}

/// `GET /todo_lists`: the person's todo lists, newest first, each linking to its page.
async fn show_todo_lists(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let rows = list_todo_lists(&*state.todo_list_repo, &user.id).await?;
    Ok(TodoListsIndexPage { layout, rows }.into_response())
}

/// `GET /todo_lists/{id}`: the todo list's page; `404` when there is none, or it is another person's.
async fn show_todo_list(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<TodoListId>,
) -> Result<Response, AppError> {
    let todo_list = find_todo_list(&*state.todo_list_repo, &user.id, &id).await?;
    let page = todo_list_page(&state, &user, layout, todo_list, None).await?;
    Ok(page.into_response())
}

/// The page of `todo_list`, with `problem` by the form it is about when a form was refused.
/// The one place the page is put together.
async fn todo_list_page(
    state: &AppState,
    user: &CurrentUser,
    layout: Layout,
    todo_list: TodoList,
    problem: Option<TodoListProblem>,
) -> Result<TodoListShowPage, AppError> {
    let options = todo_list_options(state, user).await?;
    Ok(TodoListShowPage {
        layout,
        todo_list,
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
async fn todo_list_options(
    state: &AppState,
    user: &CurrentUser,
) -> Result<TodoListOptions, AppError> {
    Ok(TodoListOptions {
        create_tag: choices(
            crate::features::tags::usecases::list_tags::list_tags(&*state.tag_repo, &user.id)
                .await?,
            |row| row.id(),
            crate::features::tags::usecases::list_tags::label,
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

/// `GET /todo_lists/new`: the blank form that adds a todo list; Cancel goes back to the list.
async fn new_todo_list(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
) -> Result<Response, AppError> {
    let options = todo_list_options(&state, &user).await?;
    let page = TodoListNewPage {
        layout,
        form: CreateTodoListForm::default(),
        problem: TodoListProblem::default(),
        options,
    };
    Ok(page.into_response())
}

/// `POST /todo_lists`: makes the todo list and goes to its page (`303`). A form that does
/// not read, names a row that is not the person's, or that the todo list refuses comes back as
/// the new page with its values and the messages, `422`.
async fn add_todo_list(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Form(form): Form<CreateTodoListForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => TodoListProblem::invalid("create", errors),
        Ok(input) => match create_todo_list(&*state.todo_list_repo, &user.id, input).await {
            Ok(id) => return Ok(Redirect::to(&format!("/todo_lists/{id}")).into_response()),
            Err(CreateTodoListError::NotYours { field }) => {
                TodoListProblem::not_yours("create", field)
            }
            Err(CreateTodoListError::Repo(error)) => return Err(error.into()),
        },
    };
    let options = todo_list_options(&state, &user).await?;
    let page = TodoListNewPage {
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
pub struct CreateTodoListForm {
    pub title: String,
    pub due_on: String,
    pub tag: String,
}

impl CreateTodoListForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<CreateTodoListInput, FieldErrors> {
        let problems = FieldErrors::from_problems([
            ("title", form::text(&self.title).err()),
            ("due_on", form::optional(&self.due_on, form::date).err()),
            (
                "tag",
                form::id::<crate::features::tags::domain::tag::TagId>(&self.tag).err(),
            ),
        ]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<CreateTodoListInput> {
        Some(CreateTodoListInput {
            title: form::text(&self.title).ok()?,
            due_on: form::optional(&self.due_on, form::date).ok()?,
            tag: form::id::<crate::features::tags::domain::tag::TagId>(&self.tag).ok()?,
        })
    }
}

/// `DELETE /todo_lists/{id}`, sent by htmx from the todo list's page: removes it and answers
/// `200` with `HX-Redirect` to the list. One that other rows still point at stays, and its page
/// comes back with the reason, `409`; `404` when there is none, or it is another person's.
async fn remove_todo_list(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<TodoListId>,
) -> Result<Response, AppError> {
    match delete_todo_list(&*state.todo_list_repo, &user.id, &id).await {
        Ok(()) => Ok(aggregate_pages::navigate_to("/todo_lists")),
        Err(DeleteTodoListError::NotFound) => Err(AppError::NotFound),
        Err(DeleteTodoListError::InUse(_)) => {
            let todo_list = find_todo_list(&*state.todo_list_repo, &user.id, &id).await?;
            let problem = TodoListProblem::in_use();
            let page = todo_list_page(&state, &user, layout, todo_list, Some(problem)).await?;
            Ok((StatusCode::CONFLICT, page).into_response())
        }
        Err(DeleteTodoListError::Repo(error)) => Err(error.into()),
    }
}

/// `POST /todo_lists/{id}/add_item`: calls `add_item` on the todo list and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// todo list refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_add_item(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<TodoListId>,
    Form(form): Form<AddItemTodoListForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => TodoListProblem::invalid("add_item", errors),
        Ok(input) => match add_item_todo_list(&*state.todo_list_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(Redirect::to(&format!("/todo_lists/{id}")).into_response()),
            Err(AddItemTodoListError::NotFound) => return Err(AppError::NotFound),
            Err(AddItemTodoListError::NotYours { field }) => {
                TodoListProblem::not_yours("add_item", field)
            }
            Err(AddItemTodoListError::Refused(refused)) => {
                TodoListProblem::refused("add_item", add_item_refusal_text(&refused))
            }
            Err(AddItemTodoListError::Repo(error)) => return Err(error.into()),
        },
    };
    let todo_list = find_todo_list(&*state.todo_list_repo, &user.id, &id).await?;
    let page = todo_list_page(&state, &user, layout, todo_list, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// What the todo list said when it refused, as a sentence the page shows by the form.
fn add_item_refusal_text(error: &TodoListError) -> String {
    match error {
        TodoListError::EmptyItem => "Empty item.",
        TodoListError::NoSuchItem => "No such item.",
    }
    .to_string()
}

/// The `add_item` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AddItemTodoListForm {
    pub text: String,
}

impl AddItemTodoListForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<AddItemTodoListInput, FieldErrors> {
        let problems = FieldErrors::from_problems([("text", form::text(&self.text).err())]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<AddItemTodoListInput> {
        Some(AddItemTodoListInput {
            text: form::text(&self.text).ok()?,
        })
    }
}

/// `POST /todo_lists/{id}/tick`: calls `tick` on the todo list and goes back to its page
/// (`303`). A form that does not read, names a row that is not the person's, or that the
/// todo list refuses comes back as the page with the messages by this form, `422`; `404` when
/// there is none, or it is another person's.
async fn send_tick(
    State(state): State<AppState>,
    user: CurrentUser,
    layout: Layout,
    Path(id): Path<TodoListId>,
    Form(form): Form<TickTodoListForm>,
) -> Result<Response, AppError> {
    let problem = match form.input() {
        Err(errors) => TodoListProblem::invalid("tick", errors),
        Ok(input) => match tick_todo_list(&*state.todo_list_repo, &user.id, &id, input).await {
            Ok(()) => return Ok(Redirect::to(&format!("/todo_lists/{id}")).into_response()),
            Err(TickTodoListError::NotFound) => return Err(AppError::NotFound),
            Err(TickTodoListError::NotYours { field }) => TodoListProblem::not_yours("tick", field),
            Err(TickTodoListError::Refused(refused)) => {
                TodoListProblem::refused("tick", tick_refusal_text(&refused))
            }
            Err(TickTodoListError::Repo(error)) => return Err(error.into()),
        },
    };
    let todo_list = find_todo_list(&*state.todo_list_repo, &user.id, &id).await?;
    let page = todo_list_page(&state, &user, layout, todo_list, Some(problem)).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}

/// What the todo list said when it refused, as a sentence the page shows by the form.
fn tick_refusal_text(error: &TodoListError) -> String {
    match error {
        TodoListError::EmptyItem => "Empty item.",
        TodoListError::NoSuchItem => "No such item.",
    }
    .to_string()
}

/// The `tick` form as the browser sends it: every field as text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TickTodoListForm {
    pub item: String,
}

impl TickTodoListForm {
    /// The use case's input, or a message for each field that does not read.
    fn input(&self) -> Result<TickTodoListInput, FieldErrors> {
        let problems = FieldErrors::from_problems([("item", form::id::<ItemId>(&self.item).err())]);
        match self.parsed() {
            Some(input) if problems.is_empty() => Ok(input),
            _ => Err(problems),
        }
    }

    /// The input, when every field reads.
    fn parsed(&self) -> Option<TickTodoListInput> {
        Some(TickTodoListInput {
            item: form::id::<ItemId>(&self.item).ok()?,
        })
    }
}

impl From<FindTodoListError> for AppError {
    fn from(error: FindTodoListError) -> AppError {
        match error {
            FindTodoListError::NotFound => AppError::NotFound,
            FindTodoListError::Repo(error) => error.into(),
        }
    }
}
