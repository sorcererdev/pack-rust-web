use super::*;
use crate::shared::{db, test};

#[tokio::test]
async fn exercise_form_choices_answers_for_the_person() {
    let pool = db::in_memory().await;
    let user = test::a_user(&pool).await;

    let choices = exercise_form_choices(
        &user.id,
    )
    .await;

    assert!(choices.is_ok(), "{choices:?}");
}
