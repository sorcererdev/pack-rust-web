use super::*;
use crate::features::accounts::domain::user::UserId;

fn a_workout() -> Workout {
    Workout::new(UserId::new(), time::macros::date!(2026 - 12 - 02))
}

#[test]
fn a_set_is_logged_on_its_entry_and_removed_from_it() {
    let mut workout = a_workout();
    workout.add_entry(ExerciseId::new());
    let entry = workout.entries[0].id;

    workout.log_set(entry, 5, 80.0).unwrap();
    let set = workout.entries[0].sets[0].id;
    workout.remove_set(entry, set).unwrap();

    assert!(workout.entries[0].sets.is_empty());
    assert_eq!(workout.log_set(entry, 0, 80.0), Err(WorkoutError::BadReps));
    assert_eq!(workout.remove_set(entry, set), Err(WorkoutError::NoSuchSet));
}

#[test]
fn an_entry_moves_up_but_not_past_the_top() {
    let mut workout = a_workout();
    workout.add_entry(ExerciseId::new());
    workout.add_entry(ExerciseId::new());
    let second = workout.entries[1].id;

    workout.move_up(1).unwrap();

    assert_eq!(workout.entries[0].id, second);
    assert_eq!(workout.move_up(0), Err(WorkoutError::CannotMove));
}
