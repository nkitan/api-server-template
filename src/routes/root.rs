use aide::axum::IntoApiResponse;
use axum::{http::StatusCode, Json};
use serde_json::json;

pub(crate) async fn get_root() -> impl IntoApiResponse {
    (StatusCode::OK, Json(json!({"status": "healthy"})))
}
