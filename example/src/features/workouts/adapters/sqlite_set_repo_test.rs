use super::*;
use crate::shared::{db, test};

#[tokio::test]
async fn stored_set_rows_read_back_change_and_go_for_their_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteSetRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();

    assert_eq!(
        repo.get(&user.id, stored.id).await.unwrap(),
        Some(stored.clone())
    );
    assert_eq!(
        repo.list(&user.id, 10, 0).await.unwrap(),
        vec![stored.clone()]
    );

    let other = sample(&pool, &user.id).await.unwrap();
    repo.delete(&user.id, other.id).await.unwrap();
    let changed = Set {
        id: stored.id,
        created_at: stored.created_at,
        ..other
    };
    assert!(repo.update(&user.id, &changed).await.unwrap());
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(changed));

    assert!(repo.delete(&user.id, stored.id).await.unwrap());
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), None);
}

#[tokio::test]
async fn another_persons_set_is_out_of_reach() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteSetRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    let stranger = UserId::new();
    let changed = Set {
        updated_at: stored.updated_at + time::Duration::hours(1),
        ..stored.clone()
    };

    assert_eq!(repo.get(&stranger, stored.id).await.unwrap(), None);
    assert_eq!(repo.list(&stranger, 10, 0).await.unwrap(), vec![]);
    assert!(!repo.update(&stranger, &changed).await.unwrap());
    assert!(!repo.delete(&stranger, stored.id).await.unwrap());
    assert_eq!(repo.get(&user.id, stored.id).await.unwrap(), Some(stored));
}

#[tokio::test]
async fn the_list_is_newest_first_a_page_at_a_time() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteSetRepo::new(pool.clone());
    let first = sample(&pool, &user.id).await.unwrap();
    let second = sample(&pool, &user.id).await.unwrap();

    assert_eq!(repo.list(&user.id, 1, 0).await.unwrap(), vec![second]);
    assert_eq!(repo.list(&user.id, 1, 1).await.unwrap(), vec![first]);
}

/// Foreign keys are on: a set cannot point at a workout that is not stored.
#[tokio::test]
async fn each_set_row_needs_a_stored_workout() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();
    let orphan = Set {
        id: SetId::new(),
        workout_id: WorkoutId::new(),
        ..stored
    };

    let inserted = SqliteSetRepo::new(pool).insert(&user.id, &orphan).await;

    assert!(inserted.is_err(), "{inserted:?}");
}

/// Foreign keys are on: a set cannot point at a exercise that is not stored.
#[tokio::test]
async fn each_set_row_needs_a_stored_exercise() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stored = sample(&pool, &user.id).await.unwrap();
    let orphan = Set {
        id: SetId::new(),
        exercise_id: ExerciseId::new(),
        ..stored
    };

    let inserted = SqliteSetRepo::new(pool).insert(&user.id, &orphan).await;

    assert!(inserted.is_err(), "{inserted:?}");
}
