use super::*;
use crate::features::exercises::adapters::memory_exercise_repo::MemoryExerciseRepo;

/// The repositories `create_exercise` reads and writes, in memory: the exercises, and
/// for each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    exercises: MemoryExerciseRepo,
}

impl Repos {
    async fn create(
        &self,
        person: UserId,
        input: CreateExerciseInput,
    ) -> Result<ExerciseId, CreateExerciseError> {
        create_exercise(&self.exercises, &person, input).await
    }
}

#[tokio::test]
async fn create_exercise_saves_it() {
    let repos = Repos::default();
    let person = UserId::new();
    let input = CreateExerciseInput {
        name: crate::shared::sample::Sample::sample(),
        added_on: crate::shared::sample::Sample::sample(),
    };

    let id = repos.create(person, input).await.unwrap();

    assert!(repos.exercises.find(&id).await.unwrap().is_some());
}
