use chrono::{Duration, Utc};
use garde::Validate;
use password_auth::{generate_hash, verify_password};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::lib::{generate_token, hash_token},
    error::AppError,
};

use super::model::*;

pub async fn register(pool: &PgPool, input: RegisterRequest) -> Result<UserResponse, AppError> {
    let username = input.username.trim().to_lowercase();
    let name = input.name.trim().to_owned();
    input.validate().map_err(|_| AppError::Validation)?;

    let password_hash = generate_hash(&input.password);

    let result = sqlx::query_as::<_, UserResponse>(
        r#"
        INSERT INTO users (id, username, name, password_hash)
        VALUES ($1, $2, $3, $4)
        RETURNING id, username, name
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(username)
    .bind(name)
    .bind(password_hash)
    .fetch_one(pool)
    .await;

    match result {
        Ok(user) => Ok(user),
        Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
            Err(AppError::Conflict)
        }
        Err(_) => Err(AppError::Database),
    }
}

pub async fn login(pool: &PgPool, input: LoginRequest) -> Result<LoginResponse, AppError> {
    let username = input.username.trim().to_lowercase();
    input.validate().map_err(|_| AppError::Validation)?;

    let account = sqlx::query_as::<_, Account>(
        r#"
        SELECT id, username, name, password_hash
        FROM users
        WHERE username = $1
        "#,
    )
    .bind(username)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::Unauthorized)?;

    verify_password(input.password.as_bytes(), &account.password_hash)
        .map_err(|_| AppError::Unauthorized)?;

    let token = generate_token();
    let token_hash = hash_token(&token);
    let expires_at = Utc::now() + Duration::days(15);

    sqlx::query(
        r#"
        INSERT INTO sessions (id, user_id, token_hash, expires_at)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(account.id)
    .bind(token_hash)
    .bind(expires_at)
    .execute(pool)
    .await?;

    Ok(LoginResponse {
        token,
        user: UserResponse {
            id: account.id,
            username: account.username,
            name: account.name,
        },
    })
}

pub async fn current_user(pool: &PgPool, token: &str) -> Result<UserResponse, AppError> {
    let token_hash = hash_token(token);

    sqlx::query_as::<_, UserResponse>(
        r#"
        SELECT u.id, u.username, u.name
        FROM sessions s
        JOIN users u ON u.id = s.user_id
        WHERE s.token_hash = $1
        AND s.expires_at > now()
        "#,
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::Unauthorized)
}

pub async fn logout(pool: &PgPool, token: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
        .bind(hash_token(token))
        .execute(pool)
        .await?;

    Ok(())
}
