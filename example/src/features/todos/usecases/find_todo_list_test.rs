use super::*;
use crate::features::todos::adapters::memory_todo_list_repo::MemoryTodoListRepo;

#[tokio::test]
async fn find_todo_list_gives_the_stored_one() {
    let repo = MemoryTodoListRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample(person);

    let found = find_todo_list(&repo, &person, &stored.id()).await.unwrap();

    assert_eq!(found, stored);
}

#[tokio::test]
async fn find_todo_list_of_a_missing_id_is_not_found() {
    let repo = MemoryTodoListRepo::default();

    let found = find_todo_list(&repo, &UserId::new(), &TodoListId::new()).await;

    assert!(
        matches!(found, Err(FindTodoListError::NotFound)),
        "{found:?}"
    );
}

#[tokio::test]
async fn find_todo_list_of_another_person_is_not_found() {
    let repo = MemoryTodoListRepo::default();
    let stored = repo.keep_a_sample(UserId::new());

    let found = find_todo_list(&repo, &UserId::new(), &stored.id()).await;

    assert!(
        matches!(found, Err(FindTodoListError::NotFound)),
        "{found:?}"
    );
}
