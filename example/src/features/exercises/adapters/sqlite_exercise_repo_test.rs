use super::*;
use crate::shared::{db, test};

#[tokio::test]
async fn stored_exercise_rows_read_back_change_and_go_for_their_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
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
    let changed = Exercise {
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
async fn another_persons_exercise_is_out_of_reach() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let stored = sample(&pool, &user.id).await.unwrap();
    let stranger = UserId::new();
    let changed = Exercise {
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
    let repo = SqliteExerciseRepo::new(pool.clone());
    let first = sample(&pool, &user.id).await.unwrap();
    let second = sample(&pool, &user.id).await.unwrap();

    assert_eq!(repo.list(&user.id, 1, 0).await.unwrap(), vec![second]);
    assert_eq!(repo.list(&user.id, 1, 1).await.unwrap(), vec![first]);
}
