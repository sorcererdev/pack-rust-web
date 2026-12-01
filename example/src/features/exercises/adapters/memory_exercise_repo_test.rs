use super::*;
use crate::features::exercises::adapters::exercise_rows::{
    copy_with_a_new_id, full_sample, with_last_items_removed,
};

/// `full_sample` over fresh ids: nothing is stored here, so nothing it points at
/// needs to be.
fn a_full_sample() -> Exercise {
    full_sample()
}

#[tokio::test]
async fn a_saved_exercise_reads_back_and_is_replaced_whole() {
    let repo = MemoryExerciseRepo::default();
    let exercise = a_full_sample();
    let smaller = with_last_items_removed(&exercise).unwrap();

    repo.save(&exercise).await.unwrap();
    repo.save(&smaller).await.unwrap();

    assert_eq!(
        repo.find(&exercise.id()).await.unwrap(),
        Some(smaller.clone())
    );
    assert_eq!(repo.list().await.unwrap(), vec![smaller]);
    assert!(repo.delete(&exercise.id()).await.unwrap());
    assert_eq!(repo.find(&exercise.id()).await.unwrap(), None);
}

#[tokio::test]
async fn a_kept_sample_is_found() {
    let repo = MemoryExerciseRepo::default();

    let kept = repo.keep_a_sample();

    assert_eq!(repo.find(&kept.id()).await.unwrap(), Some(kept));
}

/// SQLite keeps a part's own id once across every exercise; the memory repository does too.
#[tokio::test]
async fn a_part_kept_in_another_exercise_is_refused() {
    let repo = MemoryExerciseRepo::default();
    let exercise = a_full_sample();
    let copy = copy_with_a_new_id(&exercise).unwrap();
    repo.save(&exercise).await.unwrap();

    let saved = repo.save(&copy).await;

    if own_part_ids(&exercise).is_empty() {
        assert!(saved.is_ok(), "{saved:?}");
    } else {
        assert!(
            matches!(&saved, Err(RepoError::Conflict(columns)) if columns == &["id"]),
            "{saved:?}"
        );
    }
}
