use super::*;
use crate::features::accounts::domain::user::UserId;

fn a_list() -> TodoList {
    TodoList::new(UserId::new(), "Weekend".to_owned(), None, TagId::new())
}

#[test]
fn an_empty_item_is_refused() {
    let mut list = a_list();

    assert_eq!(
        list.add_item("  ".to_owned()),
        Err(TodoListError::EmptyItem)
    );
    assert!(list.items().is_empty());
}

#[test]
fn ticking_an_item_leaves_one_fewer() {
    let mut list = a_list();
    list.add_item("Paint the fence".to_owned()).unwrap();
    let item = list.items()[0].id();

    list.tick(item).unwrap();

    assert_eq!(list.left(), 0);
    assert_eq!(list.tick(ItemId::new()), Err(TodoListError::NoSuchItem));
}
