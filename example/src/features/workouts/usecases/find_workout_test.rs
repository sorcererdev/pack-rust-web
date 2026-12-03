use super::*;
use crate::features::workouts::adapters::memory_workout_repo::MemoryWorkoutRepo;

#[tokio::test]
async fn find_workout_gives_the_stored_one() {
    let repo = MemoryWorkoutRepo::default();
    let person = UserId::new();
    let stored = repo.keep_a_sample(person);

    let found = find_workout(&repo, &person, &stored.id).await.unwrap();

    assert_eq!(found, stored);
}

#[tokio::test]
async fn find_workout_of_a_missing_id_is_not_found() {
    let repo = MemoryWorkoutRepo::default();

    let found = find_workout(&repo, &UserId::new(), &WorkoutId::new()).await;

    assert!(
        matches!(found, Err(FindWorkoutError::NotFound)),
        "{found:?}"
    );
}

#[tokio::test]
async fn find_workout_of_another_person_is_not_found() {
    let repo = MemoryWorkoutRepo::default();
    let stored = repo.keep_a_sample(UserId::new());

    let found = find_workout(&repo, &UserId::new(), &stored.id).await;

    assert!(
        matches!(found, Err(FindWorkoutError::NotFound)),
        "{found:?}"
    );
}
