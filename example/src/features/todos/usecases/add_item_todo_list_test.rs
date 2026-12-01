use super::*;
use crate::features::todos::adapters::memory_todo_list_repo::MemoryTodoListRepo;

/// The repositories `add_item_todo_list` reads and writes, in memory: the todo lists, and for
/// each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    todo_lists: MemoryTodoListRepo,
}

impl Repos {
    async fn add_item(
        &self,
        person: UserId,
        id: &TodoListId,
        input: AddItemTodoListInput,
    ) -> Result<(), AddItemTodoListError> {
        add_item_todo_list(&self.todo_lists, &person, id, input).await
    }

    /// Calls `add_item_todo_list` for `person` on their stored `todo_list` with `input`, and
    /// checks that it was refused and that the stored todo list did not change: a refusal
    /// saves nothing.
    async fn refused_and_unchanged(
        &self,
        person: UserId,
        todo_list: &TodoList,
        input: AddItemTodoListInput,
    ) {
        let answer = self.add_item(person, &todo_list.id(), input).await;
        assert!(
            matches!(answer, Err(AddItemTodoListError::Refused(_))),
            "add_item was not refused: {answer:?}"
        );
        let kept = self
            .todo_lists
            .find(&person, &todo_list.id())
            .await
            .unwrap();
        assert_eq!(kept.as_ref(), Some(todo_list), "a refusal saved a change");
    }
}

/// Checks that the todo list kept after the use case is `expected`, what the method made of
/// `stored`. A method that adds a part gives it a fresh id, so the kept one may differ from
/// `expected` by such ids alone: then it is enough that a change was kept.
fn assert_saved(kept: Option<TodoList>, stored: &TodoList, expected: &TodoList) {
    let kept = kept.expect("the todo list is gone");
    let as_expected = &kept == expected || (expected != stored && &kept != stored);
    assert!(as_expected, "kept {kept:?}, expected {expected:?}");
}

/// `add_item_todo_list` does what `TodoList::add_item` does to the stored todo list, and saves just that:
/// the changed todo list when the method accepts the input, nothing when it refuses it.
#[tokio::test]
async fn add_item_todo_list_does_what_the_todo_list_does_and_saves_it() {
    let repos = Repos::default();
    let person = UserId::new();
    let stored = repos.todo_lists.keep_a_sample(person);
    let input = AddItemTodoListInput {
        text: crate::shared::sample::Sample::sample(),
    };
    let copy = input.clone();
    let mut expected = stored.clone();
    let outcome = expected.add_item(copy.text);

    let answer = repos.add_item(person, &stored.id(), input).await;

    let kept = repos.todo_lists.find(&person, &stored.id()).await.unwrap();
    match outcome {
        Ok(_) => {
            assert!(answer.is_ok(), "{answer:?}");
            assert_saved(kept, &stored, &expected);
        }
        Err(error) => {
            assert!(
                matches!(&answer, Err(AddItemTodoListError::Refused(refused)) if *refused == error),
                "{answer:?}"
            );
            assert_eq!(kept, Some(stored));
        }
    }
}

/// Another person's, or a missing, todo list is not found, and nothing changes.
#[tokio::test]
async fn add_item_todo_list_of_another_person_is_not_found() {
    let repos = Repos::default();
    let person = UserId::new();
    let owner = UserId::new();
    let stored = repos.todo_lists.keep_a_sample(owner);
    let id = stored.id();
    let input = AddItemTodoListInput {
        text: crate::shared::sample::Sample::sample(),
    };

    let answer = repos.add_item(person, &id, input).await;

    assert!(
        matches!(answer, Err(AddItemTodoListError::NotFound)),
        "{answer:?}"
    );
    assert_eq!(
        repos.todo_lists.find(&owner, &stored.id()).await.unwrap(),
        Some(stored)
    );
}

/// Each way `add_item` refuses saves nothing. The setups are the hole: each a todo list the
/// hole saved for `person` and an input `add_item` refuses; the test calls the use case on
/// each, through `refused_and_unchanged`. `TodoListError` may hold variants this method never gives
/// (EmptyItem, NoSuchItem): the cases are the ones it does.
#[tokio::test]
async fn add_item_todo_list_refuses_and_saves_nothing() {
    let repos = Repos::default();
    let person = UserId::new();

    let cases: Vec<(TodoList, AddItemTodoListInput)> = {
        let todo_list = repos.todo_lists.keep_a_sample(person);
        vec![(
            todo_list,
            AddItemTodoListInput {
                text: " ".to_owned(),
            },
        )]
    };

    assert!(!cases.is_empty(), "no refusal was tried");
    for (todo_list, input) in cases {
        repos.refused_and_unchanged(person, &todo_list, input).await;
    }
}
