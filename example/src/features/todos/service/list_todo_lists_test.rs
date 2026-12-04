use super::*;
use crate::features::todos::adapters::memory_todo_list_repo::MemoryTodoListRepo;

#[tokio::test]
async fn list_todo_lists_gives_the_persons_own_only() {
    let repo = MemoryTodoListRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample(person);
    repo.keep_a_sample(UserId::new());

    let listed = list_todo_lists(&repo, &person).await.unwrap();

    assert_eq!(listed, vec![stored]);
}

#[tokio::test]
async fn a_todo_list_has_a_label() {
    let repo = MemoryTodoListRepo::default();
    let stored = repo.keep_a_sample(UserId::new());

    assert!(!label(&stored).trim().is_empty());
}
