use super::*;
use crate::features::tasks::adapters::sqlite_task_repo::{SqliteTaskRepo, sample};
use crate::features::tasks::domain::task::Task;
use crate::shared::clock::FixedClock;
use crate::shared::{db, test};

#[tokio::test]
async fn hours_series_keeps_the_coming_days_earliest_first() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let repo = SqliteTaskRepo::new(pool.clone());
    let soon = sample(&pool, &user.id).await.unwrap();
    let past = sample(&pool, &user.id).await.unwrap();
    let past = Task {
        due_on: time::macros::date!(2026 - 11 - 01),
        hours: 3.0,
        ..past
    };
    repo.update(&user.id, &past).await.unwrap();
    let today = FixedClock(time::macros::datetime!(2026-11-27 12:00 UTC));

    let series = hours_series(&repo, &user.id, HoursSeriesInput { days: 30 }, &today).await;

    assert_eq!(series.unwrap(), vec![(soon.due_on, soon.hours)]);
}
