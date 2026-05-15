use axum::Router;

use crate::state::AppState;

pub mod health;
pub mod root;
pub mod users;

#[must_use]
pub fn api_routes() -> Router<AppState> {
    Router::new()
        .merge(health::routes())
        .merge(users::routes())
}
