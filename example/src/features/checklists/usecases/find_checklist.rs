//! A query: one checklist, whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::checklists::domain::checklist::Checklist;
use crate::features::checklists::domain::checklist::ChecklistId;
use crate::features::checklists::ports::checklist_repo::ChecklistRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum FindChecklistError {
    /// There is no checklist with this id.
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// The checklist with this id.
pub async fn find_checklist(
    checklist_repo: &dyn ChecklistRepo,
    _user: &UserId,
    id: &ChecklistId,
) -> Result<Checklist, FindChecklistError> {
    checklist_repo
        .find(id)
        .await?
        .ok_or(FindChecklistError::NotFound)
}

#[cfg(test)]
#[path = "find_checklist_test.rs"]
mod tests;
