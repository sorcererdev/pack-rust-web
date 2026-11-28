use super::*;

#[test]
fn the_columns_of_a_unique_index_are_read_without_their_table() {
    let columns =
        conflicting_columns("UNIQUE constraint failed: exercises.user_id, exercises.name");

    assert_eq!(columns, ["user_id", "name"]);
}

#[test]
fn one_column_reads_as_one() {
    let columns = conflicting_columns("UNIQUE constraint failed: users.email");

    assert_eq!(columns, ["email"]);
}

#[test]
fn a_message_that_names_no_columns_gives_none() {
    assert!(conflicting_columns("disk I/O error").is_empty());
    assert!(conflicting_columns("UNIQUE constraint failed:").is_empty());
    assert!(conflicting_columns("").is_empty());
}

#[tokio::test]
async fn a_second_row_with_a_unique_value_is_a_conflict_naming_its_columns() {
    let pool = crate::shared::db::in_memory().await;
    sqlx::query(
        "CREATE TABLE things (owner TEXT NOT NULL, name TEXT NOT NULL, UNIQUE (owner, name))",
    )
    .execute(&pool)
    .await
    .unwrap();
    let insert = "INSERT INTO things (owner, name) VALUES ('ana', 'squat')";
    sqlx::query(insert).execute(&pool).await.unwrap();

    let second = sqlx::query(insert)
        .execute(&pool)
        .await
        .map_err(RepoError::from);

    let Err(RepoError::Conflict(columns)) = second else {
        panic!("{second:?}");
    };
    assert_eq!(columns, ["owner", "name"]);
}
