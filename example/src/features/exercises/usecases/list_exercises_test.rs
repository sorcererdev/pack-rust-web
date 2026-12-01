use super::*;
use crate::features::exercises::adapters::memory_exercise_repo::MemoryExerciseRepo;

#[tokio::test]
async fn list_exercises_gives_every_one() {
    let repo = MemoryExerciseRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample();

    let listed = list_exercises(&repo, &person).await.unwrap();

    assert_eq!(listed, vec![stored]);
}

#[tokio::test]
async fn a_exercise_has_a_label() {
    let repo = MemoryExerciseRepo::default();
    let stored = repo.keep_a_sample();

    assert!(!label(&stored).trim().is_empty());
}
