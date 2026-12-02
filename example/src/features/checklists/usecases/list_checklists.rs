//! A query: every checklist, newest first.

use crate::features::accounts::domain::user::UserId;
use crate::features::checklists::domain::checklist::Checklist;
use crate::features::checklists::ports::checklist_repo::ChecklistRepo;
use crate::shared::repo::RepoError;

/// Every checklist: a shared checklist is everyone's. Newest first.
pub async fn list_checklists(
    checklist_repo: &dyn ChecklistRepo,
    _user: &UserId,
) -> Result<Vec<Checklist>, RepoError> {
    checklist_repo.list().await
}

/// How a person tells one checklist from another in a list or a `<select>`: its first text
/// field, or its id when it has none.
///
/// Example: a tag named `Home` is labelled `Home`; a checklist with no text is labelled by its id.
pub fn label(checklist: &Checklist) -> String {
    std::iter::empty::<String>()
        .chain(std::iter::once(checklist.title.to_string()))
        .next()
        .unwrap_or_else(|| checklist.id.to_string())
}

#[cfg(test)]
#[path = "list_checklists_test.rs"]
mod tests;
