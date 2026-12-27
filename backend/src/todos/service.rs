use garde::Validate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;

use super::model::*;

pub async fn create(
    pool: &PgPool,
    user_id: Uuid,
    mut input: CreateTodoRequest,
) -> Result<TodoResponse, AppError> {
    input.title = input.title.trim().to_string();
    let description = input.description.to_owned();
    input.validate().map_err(|_| AppError::Validation)?;
    let title = input.title;

    let result = sqlx::query_as::<_, TodoResponse>(
        r#"
        INSERT INTO todos (id, user_id, title, description)
        VALUES ($1, $2, $3, $4)
        RETURNING id, title, description, completed, created_at, updated_at
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(user_id)
    .bind(title)
    .bind(description)
    .fetch_one(pool)
    .await;

    match result {
        Ok(todo) => Ok(todo),
        Err(_) => Err(AppError::Database),
    }
}

pub async fn list(pool: &PgPool, user_id: Uuid) -> Result<Vec<TodoResponse>, AppError> {
    let result = sqlx::query_as::<_, TodoResponse>(
        r#"
        SELECT id, title, description, completed, created_at, updated_at
        FROM todos
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await;

    match result {
        Ok(todos) => Ok(todos),
        Err(_) => Err(AppError::Database),
    }
}

pub async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
) -> Result<Option<TodoResponse>, AppError> {
    let result = sqlx::query_as::<_, TodoResponse>(
        r#"
        SELECT id, title, description, completed, created_at, updated_at
        FROM todos
        WHERE id = $1
        AND user_id = $2
        "#,
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await;

    match result {
        Ok(todo) => Ok(todo),
        Err(_) => Err(AppError::NotFound),
    }
}

pub async fn update(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    mut input: UpdateTodoRequest,
) -> Result<TodoResponse, AppError> {
    if let Some(title) = input.title.as_mut() {
        *title = title.trim().to_string();
    }
    input.validate().map_err(|_| AppError::Validation)?;

    let title = input.title;
    let description_provided = !matches!(&input.description, DescriptionUpdate::Missing);
    let description = match &input.description {
        DescriptionUpdate::Value(value) => Some(value.clone()),
        DescriptionUpdate::Missing | DescriptionUpdate::Null => None,
    };
    let completed = input.completed;

    let result = sqlx::query_as::<_, TodoResponse>(
        r#"
        UPDATE todos
        SET title       = COALESCE($2, title),
            description = CASE
                WHEN $3 THEN $4
                ELSE description
            END,
            completed   = COALESCE($5, completed),
            updated_at  = now()
        WHERE id = $1
        AND user_id = $6
        RETURNING id, title, description, completed, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(title)
    .bind(description_provided)
    .bind(description)
    .bind(completed)
    .bind(user_id)
    .fetch_optional(pool)
    .await;

    match result {
        Ok(Some(todo)) => Ok(todo),
        Ok(None) => Err(AppError::NotFound),
        Err(_) => Err(AppError::Database),
    }
}

pub async fn delete(pool: &PgPool, user_id: Uuid, id: Uuid) -> Result<bool, AppError> {
    let result = sqlx::query("DELETE FROM todos WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(|_| AppError::Database)?;

    if result.rows_affected() > 0 {
        Ok(true)
    } else {
        Err(AppError::NotFound)
    }
}
