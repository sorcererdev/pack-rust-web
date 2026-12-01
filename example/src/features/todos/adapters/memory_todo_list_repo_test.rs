use super::*;
use crate::features::todos::adapters::todo_list_rows::{
    from_rows, full_sample, to_rows, with_last_items_removed,
};

/// `full_sample` over fresh ids, for `owner`: nothing is stored here, so nothing it points at
/// needs to be.
fn a_full_sample(owner: UserId) -> TodoList {
    full_sample(
        owner,
        crate::features::tags::domain::tag::TagId::new(),
        crate::features::tags::domain::tag::TagId::new(),
        crate::features::tags::domain::tag::TagId::new(),
    )
}

#[tokio::test]
async fn a_saved_todo_list_reads_back_and_is_replaced_whole() {
    let owner = UserId::new();
    let repo = MemoryTodoListRepo::default();
    let todo_list = a_full_sample(owner);
    let smaller = with_last_items_removed(&todo_list).unwrap();

    repo.save(&todo_list).await.unwrap();
    repo.save(&smaller).await.unwrap();

    assert_eq!(
        repo.find(&owner, &todo_list.id()).await.unwrap(),
        Some(smaller.clone())
    );
    assert_eq!(repo.list(&owner).await.unwrap(), vec![smaller]);
    assert!(repo.delete(&owner, &todo_list.id()).await.unwrap());
    assert_eq!(repo.find(&owner, &todo_list.id()).await.unwrap(), None);
}

#[tokio::test]
async fn another_persons_todo_list_is_out_of_reach() {
    let (owner, stranger) = (UserId::new(), UserId::new());
    let repo = MemoryTodoListRepo::default();
    let todo_list = a_full_sample(owner);
    let mut rows = to_rows(&todo_list);
    rows.todo_lists.owner_id = stranger;
    let taken_over = from_rows(rows).unwrap();

    repo.save(&todo_list).await.unwrap();

    assert_eq!(repo.find(&stranger, &todo_list.id()).await.unwrap(), None);
    assert_eq!(repo.list(&stranger).await.unwrap(), vec![]);
    assert!(!repo.delete(&stranger, &todo_list.id()).await.unwrap());
    assert!(matches!(
        repo.save(&taken_over).await,
        Err(RepoError::Conflict(_))
    ));
    assert_eq!(
        repo.find(&owner, &todo_list.id()).await.unwrap(),
        Some(todo_list)
    );
}
