use axum::{
    Router,
    routing::{get, post},
};

use crate::{app_state::AppState, auth};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/auth/register", post(auth::handler::register))
        .route("/api/auth/login", post(auth::handler::login))
        .route("/api/auth/me", get(auth::handler::me))
        .route("/api/auth/logout", post(auth::handler::logout))
}
