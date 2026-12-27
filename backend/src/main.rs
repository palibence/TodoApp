use std::error::Error;
use std::net::SocketAddr;

use axum::Router;
use tokio::net::TcpListener;

use crate::{app_state::AppState, db::connect};

mod app_state;
mod auth;
mod db;
mod error;
mod todos;

pub fn bearer_token(headers: &axum::http::HeaderMap) -> Result<&str, error::AppError> {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .filter(|t| !t.is_empty())
        .ok_or(error::AppError::Unauthorized)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let _ = dotenvy::dotenv();

    let pool = connect().await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let state = AppState { pool };

    let app = Router::new()
        .merge(auth::router::router())
        .merge(todos::router::router())
        .with_state(state);

    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()?;
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(address).await?;

    println!("listening on {address}");

    axum::serve(listener, app).await?;

    Ok(())
}
