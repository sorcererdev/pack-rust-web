use std::str::FromStr;

crate::id_newtype!(ThingId);

#[test]
fn an_id_reads_back_from_its_text() {
    let id = ThingId::new();

    assert_eq!(ThingId::from_str(&id.to_string()).unwrap(), id);
}

#[test]
fn ids_are_ordered_by_when_they_were_made() {
    let first = ThingId::new();
    let second = ThingId::new();

    assert!(first < second);
}

#[tokio::test]
async fn an_id_is_stored_as_text() {
    let pool = crate::shared::db::in_memory().await;
    let id = ThingId::new();

    let stored: (String, ThingId) = sqlx::query_as("SELECT typeof(?1), ?1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(stored, ("text".to_string(), id));
}
