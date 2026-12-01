use super::*;
use crate::features::todos::adapters::memory_todo_list_repo::MemoryTodoListRepo;

/// The repositories `create_todo_list` reads and writes, in memory: the todo lists, and
/// for each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    todo_lists: MemoryTodoListRepo,
}

impl Repos {
    async fn create(
        &self,
        person: UserId,
        input: CreateTodoListInput,
    ) -> Result<TodoListId, CreateTodoListError> {
        create_todo_list(&self.todo_lists, &person, input).await
    }
}

#[tokio::test]
async fn create_todo_list_saves_it_for_its_owner() {
    let repos = Repos::default();
    let person = UserId::new();
    let input = CreateTodoListInput {
        title: crate::shared::sample::Sample::sample(),
        due_on: crate::shared::sample::Sample::sample(),
        tag: crate::features::tags::domain::tag::TagId::new(),
    };

    let id = repos.create(person, input).await.unwrap();

    let stored = repos.todo_lists.find(&person, &id).await.unwrap();
    assert_eq!(stored.map(|todo_list| todo_list.owner()), Some(person));
    assert_eq!(
        repos.todo_lists.find(&UserId::new(), &id).await.unwrap(),
        None
    );
}
