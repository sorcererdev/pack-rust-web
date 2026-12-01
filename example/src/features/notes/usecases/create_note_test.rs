use super::*;
use crate::features::notes::adapters::memory_note_repo::MemoryNoteRepo;

/// The repositories `create_note` reads and writes, in memory: the notes, and
/// for each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    notes: MemoryNoteRepo,
    list: crate::features::todos::adapters::memory_todo_list_repo::MemoryTodoListRepo,
}

impl Repos {
    async fn create(
        &self,
        person: UserId,
        input: CreateNoteInput,
    ) -> Result<NoteId, CreateNoteError> {
        create_note(&self.notes, &self.list, &person, input).await
    }
}

#[tokio::test]
async fn create_note_saves_it_for_its_owner() {
    let repos = Repos::default();
    let person = UserId::new();
    let input = CreateNoteInput {
        text: crate::shared::sample::Sample::sample(),
        list: repos.list.keep_a_sample(person).id(),
    };

    let id = repos.create(person, input).await.unwrap();

    let stored = repos.notes.find(&person, &id).await.unwrap();
    assert_eq!(stored.map(|note| note.owner()), Some(person));
    assert_eq!(repos.notes.find(&UserId::new(), &id).await.unwrap(), None);
}

/// Another person's todo list is refused like a missing one, and nothing is saved.
#[tokio::test]
async fn create_note_refuses_another_persons_list() {
    let repos = Repos::default();
    let (person, stranger) = (UserId::new(), UserId::new());
    let input = CreateNoteInput {
        text: crate::shared::sample::Sample::sample(),
        list: repos.list.keep_a_sample(stranger).id(),
    };

    let created = repos.create(person, input).await;

    assert!(
        matches!(created, Err(CreateNoteError::NotYours { field: "list" })),
        "{created:?}"
    );
    assert_eq!(repos.notes.list(&person).await.unwrap(), vec![]);
}
