use axum::{Json, http::StatusCode, response::IntoResponse, response::Response};
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiSuccess<T>
where
    T: Serialize,
{
    pub ok: bool,
    pub data: T,
    pub request_id: String,
}

pub fn success<T>(status: StatusCode, data: T, request_id: String) -> Response
where
    T: Serialize,
{
    (
        status,
        Json(ApiSuccess {
            ok: true,
            data,
            request_id,
        }),
    )
        .into_response()
}
