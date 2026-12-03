use super::*;
use crate::features::workouts::adapters::memory_workout_repo::MemoryWorkoutRepo;

#[tokio::test]
async fn delete_workout_removes_it() {
    let repo = MemoryWorkoutRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample(person);

    delete_workout(&repo, &person, &stored.id).await.unwrap();

    assert_eq!(repo.find(&person, &stored.id).await.unwrap(), None);
}

#[tokio::test]
async fn delete_workout_of_a_missing_id_is_not_found() {
    let repo = MemoryWorkoutRepo::default();

    let deleted = delete_workout(&repo, &UserId::new(), &WorkoutId::new()).await;

    assert!(
        matches!(deleted, Err(DeleteWorkoutError::NotFound)),
        "{deleted:?}"
    );
}

/// Another person's workout is out of reach: not found, and still there.
#[tokio::test]
async fn delete_workout_of_another_person_is_not_found() {
    let repo = MemoryWorkoutRepo::default();
    let owner = UserId::new();
    let stored = repo.keep_a_sample(owner);

    let deleted = delete_workout(&repo, &UserId::new(), &stored.id).await;

    assert!(
        matches!(deleted, Err(DeleteWorkoutError::NotFound)),
        "{deleted:?}"
    );
    assert_eq!(repo.find(&owner, &stored.id).await.unwrap(), Some(stored));
}
