use super::*;
use crate::features::workouts::adapters::memory_workout_repo::MemoryWorkoutRepo;

#[tokio::test]
async fn list_workouts_gives_the_persons_own_only() {
    let repo = MemoryWorkoutRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample(person);
    repo.keep_a_sample(UserId::new());

    let listed = list_workouts(&repo, &person).await.unwrap();

    assert_eq!(listed, vec![stored]);
}

#[tokio::test]
async fn a_workout_has_a_label() {
    let repo = MemoryWorkoutRepo::default();
    let stored = repo.keep_a_sample(UserId::new());

    assert!(!label(&stored).trim().is_empty());
}
