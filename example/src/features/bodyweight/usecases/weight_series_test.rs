use super::*;
use crate::features::bodyweight::adapters::sqlite_weigh_in_repo::{SqliteWeighInRepo, sample};
use crate::features::bodyweight::domain::weigh_in::WeighIn;
use crate::shared::clock::FixedClock;
use crate::shared::{db, test};

#[tokio::test]
async fn weight_series_keeps_the_last_days_oldest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteWeighInRepo::new(pool.clone());
    let recent = sample(&pool, &user.id).await.unwrap();
    let old = sample(&pool, &user.id).await.unwrap();
    let old = WeighIn {
        measured_on: time::macros::date!(2026 - 08 - 01),
        kg: 84.0,
        ..old
    };
    repo.update(&user.id, &old).await.unwrap();
    let today = FixedClock(time::macros::datetime!(2026-11-27 12:00 UTC));

    let series = weight_series(&repo, &user.id, WeightSeriesInput { days: 90 }, &today).await;

    assert_eq!(series.unwrap(), vec![(recent.measured_on, recent.kg)]);
}
