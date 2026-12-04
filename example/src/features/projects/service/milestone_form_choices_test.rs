use super::*;
use crate::features::projects::adapters::sqlite_project_repo::SqliteProjectRepo;
use crate::shared::{db, test};

#[tokio::test]
async fn milestone_form_choices_answers_for_the_person() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;

    let choices = milestone_form_choices(&SqliteProjectRepo::new(pool.clone()), &user.id).await;

    assert!(choices.is_ok(), "{choices:?}");
}

/// Another person's milestones never show among the choices.
#[tokio::test]
async fn milestone_form_choices_offer_only_the_persons_own_project() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;
    let stranger = test::a_user_called(&pool, "stranger@example.test").await;
    let mine = crate::features::projects::adapters::sqlite_project_repo::sample(&pool, &user.id)
        .await
        .unwrap();
    let theirs =
        crate::features::projects::adapters::sqlite_project_repo::sample(&pool, &stranger.id)
            .await
            .unwrap();

    let choices = milestone_form_choices(&SqliteProjectRepo::new(pool.clone()), &user.id)
        .await
        .unwrap();

    assert_eq!(choices.project.label_of(mine.id), mine.label());
    assert_eq!(choices.project.label_of(theirs.id), "");
    assert_eq!(choices.project.all().len(), 1);
}
