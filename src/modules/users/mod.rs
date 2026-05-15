pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;

use axum::{Router, routing::get};

use crate::state::AppState;

#[must_use]
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/users", get(handlers::list_users).post(handlers::create_user))
        .route(
            "/users/{id}",
            get(handlers::get_user)
                .patch(handlers::update_user)
                .delete(handlers::delete_user),
        )
}
