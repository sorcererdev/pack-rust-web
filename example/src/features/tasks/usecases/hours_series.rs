//! The hours planned for the coming days, for the trend chart.

use time::Date;

use crate::features::accounts::domain::user::UserId;
use crate::features::tasks::ports::task_repo::TaskRepo;
use crate::shared::clock::Clock;
use crate::shared::repo::RepoError;

/// The most tasks the chart reads.
const MOST_TASKS: u32 = 1000;

/// What the person asks for: the tasks due in the next `days` days.
pub struct HoursSeriesInput {
    pub days: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum HoursSeriesError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Each task of `user`'s due today or in the next `input.days` days, as its due day and its
/// planned hours, earliest first.
///
/// Example: with `days` 30 on 2026-11-27, a task due 2026-12-10 is in and one due 2027-02-01 is
/// not; neither is one due 2026-11-01.
pub async fn hours_series(
    task_repo: &dyn TaskRepo,
    user: &UserId,
    input: HoursSeriesInput,
    clock: &dyn Clock,
) -> Result<Vec<(Date, f64)>, HoursSeriesError> {
    let today = clock.now().date();
    let last_day = today + time::Duration::days(input.days);
    let tasks = task_repo.list(user, MOST_TASKS, 0).await?;
    let mut series: Vec<(Date, f64)> = tasks
        .into_iter()
        .filter(|task| task.due_on >= today && task.due_on <= last_day)
        .map(|task| (task.due_on, task.hours))
        .collect();
    series.sort_by_key(|(day, _)| *day);
    Ok(series)
}

#[cfg(test)]
#[path = "hours_series_test.rs"]
mod tests;
