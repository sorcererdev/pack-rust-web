use super::*;
use crate::features::exercises::adapters::memory_exercise_repo::MemoryExerciseRepo;

#[tokio::test]
async fn delete_exercise_removes_it() {
    let repo = MemoryExerciseRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample();

    delete_exercise(&repo, &person, &stored.id()).await.unwrap();

    assert_eq!(repo.find(&stored.id()).await.unwrap(), None);
}

#[tokio::test]
async fn delete_exercise_of_a_missing_id_is_not_found() {
    let repo = MemoryExerciseRepo::default();

    let deleted = delete_exercise(&repo, &UserId::new(), &ExerciseId::new()).await;

    assert!(
        matches!(deleted, Err(DeleteExerciseError::NotFound)),
        "{deleted:?}"
    );
}
