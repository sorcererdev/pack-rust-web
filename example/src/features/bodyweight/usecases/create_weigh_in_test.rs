use sqlx::SqlitePool;

use super::*;
use crate::features::bodyweight::adapters::sqlite_weigh_in_repo::{SqliteWeighInRepo, sample};
use crate::shared::clock::FixedClock;
use crate::shared::{db, test};

/// The input of a sample weigh in whose row is removed again: its references stay
/// stored as `user`'s, and its values are free for a new row.
async fn an_input(pool: &SqlitePool, user: &UserId) -> WeighInInput {
    let template = sample(pool, user).await.unwrap();
    SqliteWeighInRepo::new(pool.clone())
        .delete(user, template.id)
        .await
        .unwrap();
    template.as_input()
}

/// `create_weigh_in` for `user`, with every repository it takes over `pool`.
async fn created(
    pool: &SqlitePool,
    user: &UserId,
    input: WeighInInput,
) -> Result<WeighIn, CreateWeighInError> {
    create_weigh_in(
        &SqliteWeighInRepo::new(pool.clone()),
        &FixedClock::default(),
        user,
        input,
    )
    .await
}

#[tokio::test]
async fn create_weigh_in_keeps_it_for_the_user() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWeighInRepo::new(pool.clone());
    let input = an_input(&pool, &user.id).await;

    let created = created(&pool, &user.id, input.clone()).await.unwrap();

    assert_eq!(created.as_input(), input);
    assert_eq!(repo.get(&user.id, created.id).await.unwrap(), Some(created));
}
