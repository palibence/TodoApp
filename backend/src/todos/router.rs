use axum::{Router, routing::get};

use crate::app_state::AppState;
use crate::todos::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/todos",
            get(handler::list_todos).post(handler::create_todo),
        )
        .route(
            "/api/todos/{id}",
            get(handler::find_todo_by_id)
                .put(handler::update_todo)
                .patch(handler::update_todo)
                .delete(handler::delete_todo),
        )
}
