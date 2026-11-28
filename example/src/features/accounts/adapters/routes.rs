//! The accounts routes: sign up, log in, log out, and the account page.

use axum::Router;
use axum::extract::{Form, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use tower_sessions::Session;

use crate::app::AppState;
use crate::features::accounts::adapters::current_user::CurrentUser;
use crate::features::accounts::adapters::pages::account::AccountPage;
use crate::features::accounts::adapters::pages::log_in::{LogInForm, LogInPage};
use crate::features::accounts::adapters::pages::sign_up::{SignUpForm, SignUpPage};
use crate::features::accounts::domain::user::User;
use crate::features::accounts::usecases::log_in::{LogInError, LogInInput, log_in};
use crate::features::accounts::usecases::sign_up::{SignUpError, SignUpInput, sign_up};
use crate::shared::error::AppError;
use crate::shared::flash::{self, Flash};
use crate::shared::form::FieldErrors;
use crate::shared::htmx::{self, HxRequest};
use crate::shared::layout::Layout;
use crate::shared::signed_in::{self, SignedIn};

// The tests sit here, not at the end: `spellbook new endpoint` adds each handler at the end.
#[cfg(test)]
#[path = "routes_test.rs"]
mod tests;

pub fn routes() -> Router<AppState> {
    Router::new()
        // routes
        .route("/account", get(show_account))
        .route("/log-out", post(log_out))
        .route("/log-in", get(show_log_in).post(submit_log_in))
        .route("/sign-up", get(show_sign_up).post(submit_sign_up))
}

async fn show_sign_up(layout: Layout) -> SignUpPage {
    SignUpPage {
        layout,
        form: SignUpForm::default(),
        errors: FieldErrors::default(),
    }
}

/// A new account signs in at once and lands on the home page; a form with problems comes back
/// with them, `422`.
async fn submit_sign_up(
    State(state): State<AppState>,
    layout: Layout,
    hx: HxRequest,
    session: Session,
    Form(form): Form<SignUpForm>,
) -> Result<Response, AppError> {
    let input = SignUpInput {
        email: form.email.clone(),
        password: form.password.clone(),
    };
    match sign_up(state.users.as_ref(), state.clock.as_ref(), input).await {
        Ok(user) => {
            start_session(&session, &user).await?;
            flash::set(&session, Flash::success("Welcome! Your account is ready.")).await;
            Ok(htmx::redirect(hx, "/"))
        }
        Err(SignUpError::Invalid(errors)) => Ok(sign_up_again(layout, form, errors)),
        Err(SignUpError::EmailTaken) => {
            let errors = FieldErrors::default()
                .with("email", "That email already has an account; log in instead");
            Ok(sign_up_again(layout, form, errors))
        }
        Err(error) => Err(error.into()),
    }
}

fn sign_up_again(layout: Layout, form: SignUpForm, errors: FieldErrors) -> Response {
    let form = SignUpForm {
        password: String::new(),
        ..form
    };
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        SignUpPage {
            layout,
            form,
            errors,
        },
    )
        .into_response()
}

async fn show_log_in(layout: Layout) -> LogInPage {
    LogInPage {
        layout,
        form: LogInForm::default(),
        problem: None,
    }
}

/// The right email and password sign in and land on the home page; anything else comes back
/// with one message that does not say which was wrong, `422`.
async fn submit_log_in(
    State(state): State<AppState>,
    layout: Layout,
    hx: HxRequest,
    session: Session,
    Form(form): Form<LogInForm>,
) -> Result<Response, AppError> {
    let input = LogInInput {
        email: form.email.clone(),
        password: form.password.clone(),
    };
    match log_in(state.users.as_ref(), input).await {
        Ok(user) => {
            start_session(&session, &user).await?;
            flash::set(&session, Flash::success("Welcome back.")).await;
            Ok(htmx::redirect(hx, "/"))
        }
        Err(LogInError::BadCredentials) => {
            let form = LogInForm {
                password: String::new(),
                ..form
            };
            let problem = Some(LogInError::BadCredentials.to_string());
            Ok((
                StatusCode::UNPROCESSABLE_ENTITY,
                LogInPage {
                    layout,
                    form,
                    problem,
                },
            )
                .into_response())
        }
        Err(error) => Err(error.into()),
    }
}

async fn log_out(hx: HxRequest, session: Session) -> Result<Response, AppError> {
    signed_in::forget(&session).await.map_err(session_failed)?;
    flash::set(&session, Flash::success("You are logged out.")).await;
    Ok(htmx::redirect(hx, "/"))
}

async fn show_account(user: CurrentUser, layout: Layout) -> AccountPage {
    AccountPage {
        layout,
        email: user.email.as_str().to_string(),
    }
}

async fn start_session(session: &Session, user: &User) -> Result<(), AppError> {
    let who = SignedIn {
        user_id: user.id.to_string(),
        email: user.email.as_str().to_string(),
    };
    signed_in::remember(session, &who)
        .await
        .map_err(session_failed)
}

fn session_failed(error: tower_sessions::session::Error) -> AppError {
    AppError::Internal(format!("the session could not be saved: {error}"))
}

impl From<SignUpError> for AppError {
    fn from(error: SignUpError) -> AppError {
        match error {
            SignUpError::Invalid(errors) => AppError::Invalid(errors),
            other => AppError::Internal(other.to_string()),
        }
    }
}

impl From<LogInError> for AppError {
    fn from(error: LogInError) -> AppError {
        match error {
            LogInError::BadCredentials => AppError::Unauthorized,
            LogInError::Repo(error) => error.into(),
        }
    }
}
