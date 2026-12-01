use super::*;
use crate::features::exercises::adapters::memory_exercise_repo::MemoryExerciseRepo;

#[tokio::test]
async fn find_exercise_gives_the_stored_one() {
    let repo = MemoryExerciseRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample();

    let found = find_exercise(&repo, &person, &stored.id()).await.unwrap();

    assert_eq!(found, stored);
}

#[tokio::test]
async fn find_exercise_of_a_missing_id_is_not_found() {
    let repo = MemoryExerciseRepo::default();

    let found = find_exercise(&repo, &UserId::new(), &ExerciseId::new()).await;

    assert!(
        matches!(found, Err(FindExerciseError::NotFound)),
        "{found:?}"
    );
}
