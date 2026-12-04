use super::*;
use crate::features::workouts::adapters::memory_workout_repo::MemoryWorkoutRepo;

/// The repositories `create_workout` reads and writes, in memory: the workouts, and
/// for each reference in its input to a root that is one person's, that root's.
#[derive(Default)]
struct Repos {
    workouts: MemoryWorkoutRepo,
}

impl Repos {
    async fn create(
        &self,
        person: UserId,
        input: CreateWorkoutInput,
    ) -> Result<WorkoutId, CreateWorkoutError> {
        create_workout(&self.workouts, &person, input).await
    }
}

#[tokio::test]
async fn create_workout_saves_it_for_its_owner() {
    let repos = Repos::default();
    let person = UserId::new();
    let input = CreateWorkoutInput {
        performed_on: crate::shared::sample::Sample::sample(),
    };

    let id = repos.create(person, input).await.unwrap();

    let stored = repos.workouts.find(&person, &id).await.unwrap();
    assert_eq!(stored.map(|workout| workout.owner), Some(person));
    assert_eq!(
        repos.workouts.find(&UserId::new(), &id).await.unwrap(),
        None
    );
}
