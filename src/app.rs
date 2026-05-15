use axum::{
    Router,
    extract::{DefaultBodyLimit, Extension},
    http::{HeaderName, Method, StatusCode, header},
    middleware,
    response::{IntoResponse, Response},
};
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

use crate::{
    common::{error::AppError, request_id::RequestId},
    modules,
    state::AppState,
};

#[must_use]
pub fn build_app(state: AppState) -> Router {
    let request_body_limit_bytes = state.config.request_body_limit_bytes;
    let cors = build_cors_layer();

    Router::new()
        .merge(modules::root::routes())
        .route("/health", axum::routing::get(modules::health::health))
        .nest("/api/v1", modules::api_routes())
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .with_state(state)
        .layer(DefaultBodyLimit::max(request_body_limit_bytes))
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn(
            crate::middleware::security_headers::security_headers,
        ))
        .layer(middleware::from_fn(
            crate::middleware::request_id::request_id,
        ))
}

fn build_cors_layer() -> CorsLayer {
    CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::ACCEPT,
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("x-request-id"),
        ])
}

async fn not_found(Extension(request_id): Extension<RequestId>) -> Response {
    AppError::not_found("The requested endpoint was not found.")
        .with_request_id(request_id.0)
        .into_response()
}

async fn method_not_allowed(Extension(request_id): Extension<RequestId>) -> Response {
    AppError::new(
        StatusCode::METHOD_NOT_ALLOWED,
        "METHOD_NOT_ALLOWED",
        "The HTTP method is not allowed for this endpoint.",
    )
    .with_request_id(request_id.0)
    .into_response()
}
