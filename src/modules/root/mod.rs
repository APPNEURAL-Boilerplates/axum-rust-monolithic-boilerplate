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
    Router::new().route("/", get(root))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RootResponse {
    name: &'static str,
    version: &'static str,
    environment: String,
    docs: DocsLinks,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DocsLinks {
    health: &'static str,
    users: &'static str,
}

pub async fn root(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> Response {
    success(
        StatusCode::OK,
        RootResponse {
            name: env!("CARGO_PKG_NAME"),
            version: env!("CARGO_PKG_VERSION"),
            environment: state.config.environment,
            docs: DocsLinks {
                health: "/health",
                users: "/api/v1/users",
            },
        },
        request_id.0,
    )
}
