pub mod tips;
pub mod admin;
pub mod auth;
pub mod blogs;
pub mod contact;
pub mod courses;
pub mod daily;
pub mod newsletter;
pub mod projects;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::config::AppConfig;
use crate::db::DbPool;
use crate::integrations::Integrations;

#[derive(Clone)]
pub struct AppState {
    pub cfg: AppConfig,
    pub db: DbPool,
    pub integrations: Integrations,
}

pub fn json_err(status: StatusCode, msg: &str) -> Response {
    (status, Json(json!({ "error": msg }))).into_response()
}

pub fn json_ok(value: Value) -> Response {
    (StatusCode::OK, Json(value)).into_response()
}

pub fn load_settings(db: &DbPool) -> Option<Value> {
    let conn = db.lock().ok()?;
    let raw: String = conn
        .query_row(
            "SELECT data_json FROM settings WHERE id_field = 'admin-config'",
            [],
            |r| r.get(0),
        )
        .ok()?;
    serde_json::from_str(&raw).ok()
}
