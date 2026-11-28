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
use crate::features::bodyweight::adapters::sqlite_weigh_in_repo::SqliteWeighInRepo;
use crate::features::bodyweight::ports::weigh_in_repo::WeighInRepo;
use crate::features::exercises::adapters::sqlite_exercise_repo::SqliteExerciseRepo;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::features::workouts::adapters::sqlite_set_repo::SqliteSetRepo;
use crate::features::workouts::adapters::sqlite_workout_repo::SqliteWorkoutRepo;
use crate::features::workouts::ports::set_repo::SetRepo;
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
    pub exercise_repo: Arc<dyn ExerciseRepo>,
    pub workout_repo: Arc<dyn WorkoutRepo>,
    pub set_repo: Arc<dyn SetRepo>,
    pub weigh_in_repo: Arc<dyn WeighInRepo>,
}

/// The state the server runs with: each port gets its SQLite adapter over the one pool.
pub fn state(pool: &SqlitePool, clock: Arc<dyn Clock>) -> AppState {
    AppState {
        clock,
        users: Arc::new(SqliteUserRepo::new(pool.clone())),
        exercise_repo: Arc::new(SqliteExerciseRepo::new(pool.clone())),
        workout_repo: Arc::new(SqliteWorkoutRepo::new(pool.clone())),
        set_repo: Arc::new(SqliteSetRepo::new(pool.clone())),
        weigh_in_repo: Arc::new(SqliteWeighInRepo::new(pool.clone())),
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
        .merge(crate::features::bodyweight::adapters::routes::routes())
        .merge(crate::features::exercises::adapters::routes::routes())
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
