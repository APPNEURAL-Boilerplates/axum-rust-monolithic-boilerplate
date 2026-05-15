use axum::{
    Json,
    extract::{Extension, Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::Response,
};
use serde::Serialize;

use crate::{
    common::{error::AppError, request_id::RequestId, response::success},
    state::AppState,
};

use super::dto::{CreateUserRequest, UpdateUserRequest, UserResponse};

pub async fn list_users(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> Response {
    let users = state
        .user_service
        .list_users()
        .await
        .into_iter()
        .map(UserResponse::from)
        .collect::<Vec<_>>();

    success(StatusCode::OK, users, request_id.0)
}

pub async fn create_user(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    payload: Result<Json<CreateUserRequest>, JsonRejection>,
) -> Result<Response, AppError> {
    let Json(payload) = payload
        .map_err(AppError::invalid_json)
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    let user = state
        .user_service
        .create_user(payload)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(success(
        StatusCode::CREATED,
        UserResponse::from(user),
        request_id.0,
    ))
}

pub async fn get_user(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(id): Path<String>,
) -> Result<Response, AppError> {
    let user = state
        .user_service
        .get_user(&id)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(success(StatusCode::OK, UserResponse::from(user), request_id.0))
}

pub async fn update_user(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(id): Path<String>,
    payload: Result<Json<UpdateUserRequest>, JsonRejection>,
) -> Result<Response, AppError> {
    let Json(payload) = payload
        .map_err(AppError::invalid_json)
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    let user = state
        .user_service
        .update_user(&id, payload)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(success(StatusCode::OK, UserResponse::from(user), request_id.0))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DeleteUserResponse {
    deleted: bool,
}

pub async fn delete_user(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(id): Path<String>,
) -> Result<Response, AppError> {
    state
        .user_service
        .delete_user(&id)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(success(
        StatusCode::OK,
        DeleteUserResponse { deleted: true },
        request_id.0,
    ))
}
