use super::*;
use crate::features::exercises::adapters::sqlite_exercise_repo::SqliteExerciseRepo;
use crate::shared::clock::FixedClock;
use crate::shared::{db, test};

#[tokio::test]
async fn create_exercise_works() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteExerciseRepo::new(pool.clone());
    let input = CreateExerciseInput {
        name: "Back squat".to_string(),
    };

    let result = create_exercise(&repo, &user.id, input, &FixedClock::default()).await;

    assert_eq!(repo.list(&user.id).await.unwrap(), vec![result.unwrap()]);
}

#[tokio::test]
async fn an_empty_name_is_invalid() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let input = CreateExerciseInput {
        name: " ".to_string(),
    };

    let result = create_exercise(
        &SqliteExerciseRepo::new(pool.clone()),
        &user.id,
        input,
        &FixedClock::default(),
    )
    .await;

    assert!(
        matches!(result, Err(CreateExerciseError::Invalid(_))),
        "{result:?}"
    );
}
