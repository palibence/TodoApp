use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use uuid::Uuid;

use crate::{
    app_state::AppState,
    auth::service as auth_service,
    bearer_token,
    error::AppError,
    todos::{
        model::{CreateTodoRequest, TodoResponse, UpdateTodoRequest},
        service,
    },
};

pub async fn create_todo(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateTodoRequest>,
) -> Result<Json<TodoResponse>, AppError> {
    let token = bearer_token(&headers)?;
    let user = auth_service::current_user(&state.pool, token).await?;
    let todo = service::create(&state.pool, user.id, input).await?;
    Ok(Json(todo))
}

pub async fn list_todos(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<TodoResponse>>, AppError> {
    let token = bearer_token(&headers)?;
    let user = auth_service::current_user(&state.pool, token).await?;
    let todos = service::list(&state.pool, user.id).await?;
    Ok(Json(todos))
}

pub async fn find_todo_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<Json<TodoResponse>, AppError> {
    let token = bearer_token(&headers)?;
    let user = auth_service::current_user(&state.pool, token).await?;
    let todo = service::find_by_id(&state.pool, id, user.id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(todo))
}

pub async fn update_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(input): Json<UpdateTodoRequest>,
) -> Result<Json<TodoResponse>, AppError> {
    let token = bearer_token(&headers)?;
    let user = auth_service::current_user(&state.pool, token).await?;
    let todo = service::update(&state.pool, user.id, id, input).await?;
    Ok(Json(todo))
}

pub async fn delete_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<StatusCode, AppError> {
    let token = bearer_token(&headers)?;
    let user = auth_service::current_user(&state.pool, token).await?;
    service::delete(&state.pool, user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
