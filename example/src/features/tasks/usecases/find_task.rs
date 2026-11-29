//! One of a person's tasks, by its id: what editing it starts from.

use crate::features::accounts::domain::user::UserId;
use crate::features::tasks::domain::task::Task;
use crate::features::tasks::domain::task::TaskId;
use crate::features::tasks::ports::task_repo::TaskRepo;
use crate::shared::repo::RepoError;

/// `user`'s task `id`; `None` when there is none, or it is another person's.
pub async fn find_task(
    task_repo: &dyn TaskRepo,
    user: &UserId,
    id: TaskId,
) -> Result<Option<Task>, RepoError> {
    task_repo.get(user, id).await
}

#[cfg(test)]
#[path = "find_task_test.rs"]
mod tests;
