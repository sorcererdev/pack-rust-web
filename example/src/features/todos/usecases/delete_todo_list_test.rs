use super::*;
use crate::features::todos::adapters::memory_todo_list_repo::MemoryTodoListRepo;

#[tokio::test]
async fn delete_todo_list_removes_it() {
    let repo = MemoryTodoListRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample(person);

    delete_todo_list(&repo, &person, &stored.id())
        .await
        .unwrap();

    assert_eq!(repo.find(&person, &stored.id()).await.unwrap(), None);
}

#[tokio::test]
async fn delete_todo_list_of_a_missing_id_is_not_found() {
    let repo = MemoryTodoListRepo::default();

    let deleted = delete_todo_list(&repo, &UserId::new(), &TodoListId::new()).await;

    assert!(
        matches!(deleted, Err(DeleteTodoListError::NotFound)),
        "{deleted:?}"
    );
}

/// Another person's todo list is out of reach: not found, and still there.
#[tokio::test]
async fn delete_todo_list_of_another_person_is_not_found() {
    let repo = MemoryTodoListRepo::default();
    let owner = UserId::new();
    let stored = repo.keep_a_sample(owner);

    let deleted = delete_todo_list(&repo, &UserId::new(), &stored.id()).await;

    assert!(
        matches!(deleted, Err(DeleteTodoListError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.find(&owner, &stored.id()).await.unwrap(), Some(stored));
}
