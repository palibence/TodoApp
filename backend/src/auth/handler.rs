use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};

use crate::{
    app_state::AppState,
    auth::{
        model::{LoginRequest, LoginResponse, RegisterRequest, UserResponse},
        service,
    },
    bearer_token,
    error::AppError,
};

pub async fn register(
    State(state): State<AppState>,
    Json(input): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<UserResponse>), AppError> {
    let user = service::register(&state.pool, input).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let response = service::login(&state.pool, input).await?;
    Ok(Json(response))
}

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserResponse>, AppError> {
    let token = bearer_token(&headers)?;
    let user = service::current_user(&state.pool, token).await?;
    Ok(Json(user))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, AppError> {
    let token = bearer_token(&headers)?;
    service::logout(&state.pool, token).await?;
    Ok(StatusCode::NO_CONTENT)
}
