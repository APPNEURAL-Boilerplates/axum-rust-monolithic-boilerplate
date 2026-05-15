use axum::{
    Router,
    extract::{Extension, State},
    http::StatusCode,
    response::Response,
    routing::get,
};
use serde::Serialize;

use crate::{
    common::{request_id::RequestId, response::success},
    state::AppState,
};

#[must_use]
pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(health))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
    environment: String,
}

pub async fn health(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> Response {
    success(
        StatusCode::OK,
        HealthResponse {
            status: "healthy",
            version: env!("CARGO_PKG_VERSION"),
            environment: state.config.environment,
        },
        request_id.0,
    )
}
