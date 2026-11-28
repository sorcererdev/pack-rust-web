//! A person's weight over the last days, for the trend chart.

use time::Date;

use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::ports::weigh_in_repo::WeighInRepo;
use crate::shared::clock::Clock;
use crate::shared::repo::RepoError;

/// The most weigh-ins the chart reads: more than a year of daily ones.
const MOST_WEIGH_INS: u32 = 1000;

/// What the person asks for: the weigh-ins of the last `days` days.
pub struct WeightSeriesInput {
    pub days: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum WeightSeriesError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Each weigh-in of `user`'s measured in the last `input.days` days (or later), as its date and
/// kilograms, oldest first.
///
/// Example: with `days` 90 on 2026-11-27, a weigh-in of 2026-09-01 is in and one of 2026-08-01
/// is not.
pub async fn weight_series(
    weigh_in_repo: &dyn WeighInRepo,
    user: &UserId,
    input: WeightSeriesInput,
    clock: &dyn Clock,
) -> Result<Vec<(Date, f64)>, WeightSeriesError> {
    let since = clock.now().date() - time::Duration::days(input.days);
    let weigh_ins = weigh_in_repo.list(user, MOST_WEIGH_INS, 0).await?;
    let mut series: Vec<(Date, f64)> = weigh_ins
        .into_iter()
        .filter(|weigh_in| weigh_in.measured_on >= since)
        .map(|weigh_in| (weigh_in.measured_on, weigh_in.kg))
        .collect();
    series.sort_by_key(|(day, _)| *day);
    Ok(series)
}

#[cfg(test)]
#[path = "weight_series_test.rs"]
mod tests;
