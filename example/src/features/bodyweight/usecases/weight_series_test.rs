use super::*;
use crate::features::bodyweight::adapters::sqlite_weigh_in_repo::SqliteWeighInRepo;
use crate::shared::{db, test};

#[tokio::test]
async fn weight_series_works() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let input = WeightSeriesInput {
        todo_field: Default::default(),
    };

    let result = weight_series(&SqliteWeighInRepo::new(pool.clone()), &user.id, input).await;

    assert!(result.is_ok(), "{result:?}");
}
