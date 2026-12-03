//! The app: its state (one adapter per port, shared by every handler) and its router.

use std::sync::Arc;

use axum::Router;
use axum::middleware;
use axum::routing::get;
use sqlx::SqlitePool;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;
use tower_sessions::SessionManagerLayer;
use tower_sessions_sqlx_store::SqliteStore;

use crate::features::accounts::adapters::sqlite_user_repo::SqliteUserRepo;
use crate::features::accounts::ports::user_repo::UserRepo;
use crate::features::checklists::adapters::sqlite_checklist_repo::SqliteChecklistRepo;
use crate::features::checklists::ports::checklist_repo::ChecklistRepo;
use crate::features::exercises::adapters::sqlite_exercise_repo::SqliteExerciseRepo;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::features::notes::adapters::sqlite_note_repo::SqliteNoteRepo;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::features::projects::adapters::sqlite_milestone_repo::SqliteMilestoneRepo;
use crate::features::projects::adapters::sqlite_project_repo::SqliteProjectRepo;
use crate::features::projects::ports::milestone_repo::MilestoneRepo;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::features::tags::adapters::sqlite_tag_repo::SqliteTagRepo;
use crate::features::tags::ports::tag_repo::TagRepo;
use crate::features::tasks::adapters::sqlite_task_repo::SqliteTaskRepo;
use crate::features::tasks::ports::task_repo::TaskRepo;
use crate::features::todos::adapters::sqlite_todo_list_repo::SqliteTodoListRepo;
use crate::features::todos::ports::todo_list_repo::TodoListRepo;
use crate::features::workouts::adapters::sqlite_workout_repo::SqliteWorkoutRepo;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::clock::Clock;
use crate::shared::csrf;
use crate::shared::pages::home;
use crate::shared::pages::not_found;

/// What every handler can reach through `State<AppState>`: the clock and the features' ports.
/// `spellbook new adapter` adds a port's field here and its adapter in `state`.
#[derive(Clone)]
pub struct AppState {
    pub clock: Arc<dyn Clock>,
    pub users: Arc<dyn UserRepo>,
    pub project_repo: Arc<dyn ProjectRepo>,
    pub task_repo: Arc<dyn TaskRepo>,
    pub milestone_repo: Arc<dyn MilestoneRepo>,
    pub tag_repo: Arc<dyn TagRepo>,
    pub todo_list_repo: Arc<dyn TodoListRepo>,
    pub note_repo: Arc<dyn NoteRepo>,
    pub exercise_repo: Arc<dyn ExerciseRepo>,
    pub checklist_repo: Arc<dyn ChecklistRepo>,
    pub workout_repo: Arc<dyn WorkoutRepo>,
}

/// The state the server runs with: each port gets its SQLite adapter over the one pool.
pub fn state(pool: &SqlitePool, clock: Arc<dyn Clock>) -> AppState {
    AppState {
        clock,
        users: Arc::new(SqliteUserRepo::new(pool.clone())),
        project_repo: Arc::new(SqliteProjectRepo::new(pool.clone())),
        task_repo: Arc::new(SqliteTaskRepo::new(pool.clone())),
        milestone_repo: Arc::new(SqliteMilestoneRepo::new(pool.clone())),
        tag_repo: Arc::new(SqliteTagRepo::new(pool.clone())),
        todo_list_repo: Arc::new(SqliteTodoListRepo::new(pool.clone())),
        note_repo: Arc::new(SqliteNoteRepo::new(pool.clone())),
        exercise_repo: Arc::new(SqliteExerciseRepo::new(pool.clone())),
        checklist_repo: Arc::new(SqliteChecklistRepo::new(pool.clone())),
        workout_repo: Arc::new(SqliteWorkoutRepo::new(pool.clone())),
    }
}

/// The router: every feature's routes, the home page, the static files, and the layers every
/// request passes (sessions, the cross-origin guard, request logs).
///
/// Example: `build(state, sessions)` serves `GET /` (the home page) and `GET /static/app.css`.
pub fn build(state: AppState, sessions: SessionManagerLayer<SqliteStore>) -> Router {
    Router::new()
        // spellbook:region routes (from src/features/*/mod.rs; edit .sorcerer/spellbook/regions.toml, not this block)
        .merge(crate::features::accounts::adapters::routes::routes())
        .merge(crate::features::checklists::adapters::routes::routes())
        .merge(crate::features::exercises::adapters::routes::routes())
        .merge(crate::features::notes::adapters::routes::routes())
        .merge(crate::features::projects::adapters::routes::routes())
        .merge(crate::features::tags::adapters::routes::routes())
        .merge(crate::features::tasks::adapters::routes::routes())
        .merge(crate::features::todo_lists::adapters::routes::routes())
        .merge(crate::features::todos::adapters::routes::routes())
        .merge(crate::features::workouts::adapters::routes::routes())
        // spellbook:end routes
        .route("/", get(home::show))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(not_found::show)
        .layer(middleware::from_fn(csrf::refuse_cross_origin))
        .layer(sessions)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[cfg(test)]
#[path = "app_test.rs"]
mod tests;
