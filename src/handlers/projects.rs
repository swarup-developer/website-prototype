use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};

use crate::auth::require_admin;
use crate::handlers::{json_err, AppState};
use crate::util::{generate_slug, new_id, now_iso, sanitize_html};

fn row_to_project(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "name": r.get::<_, String>(1)?,
        "slug": r.get::<_, String>(2)?,
        "description": r.get::<_, String>(3)?,
        "projectLink": r.get::<_, Option<String>>(4)?,
        "createdAt": r.get::<_, String>(5)?,
        "lastUpdatedAt": r.get::<_, String>(6)?
    }))
}

pub async fn list_projects(State(state): State<AppState>) -> Response {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let mut stmt = match conn.prepare(
        "SELECT id, name, slug, description, project_link, created_at, last_updated_at
         FROM projects ORDER BY created_at DESC",
    ) {
        Ok(s) => s,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };
    let items: Vec<Value> = stmt
        .query_map([], row_to_project)
        .map(|it| it.flatten().collect())
        .unwrap_or_default();
    (StatusCode::OK, Json(Value::Array(items))).into_response()
}

pub async fn get_project(State(state): State<AppState>, Path(id_or_slug): Path<String>) -> Response {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let project = conn
        .query_row(
            "SELECT id, name, slug, description, project_link, created_at, last_updated_at
             FROM projects WHERE id = ?1 OR slug = ?1 LIMIT 1",
            params![id_or_slug],
            row_to_project,
        )
        .optional()
        .unwrap_or(None);
    match project {
        Some(p) => (StatusCode::OK, Json(p)).into_response(),
        None => json_err(StatusCode::NOT_FOUND, "Project not found."),
    }
}

pub async fn create_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
    let description = body.get("description").and_then(|v| v.as_str()).unwrap_or("");
    if name.is_empty() || description.trim().is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Name and description are required.");
    }
    let project_link = body
        .get("projectLink")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let id = new_id();
    let slug = generate_slug(name);
    let safe_desc = sanitize_html(description);
    let now = now_iso();

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    if let Err(e) = conn.execute(
        "INSERT INTO projects (id, name, slug, description, project_link, created_at, last_updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![id, name, slug, safe_desc, project_link, now],
    ) {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Failed to add project: {e}"));
    }
    (StatusCode::CREATED, Json(json!({ "message": "Project created.", "id": id, "slug": slug }))).into_response()
}

pub async fn update_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let existing: Option<(String, String, Option<String>)> = conn
        .query_row(
            "SELECT name, description, project_link FROM projects WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .unwrap_or(None);
    let Some((old_name, old_desc, old_link)) = existing else {
        return json_err(StatusCode::NOT_FOUND, "Project not found.");
    };

    let name = body.get("name").and_then(|v| v.as_str()).map(|s| s.trim().to_string()).unwrap_or(old_name);
    let slug = generate_slug(&name);
    let desc = body.get("description").and_then(|v| v.as_str()).map(sanitize_html).unwrap_or(old_desc);
    let link = if body.get("projectLink").is_some() {
        body.get("projectLink").and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    } else {
        old_link
    };
    let now = now_iso();

    let _ = conn.execute(
        "UPDATE projects SET name = ?1, slug = ?2, description = ?3, project_link = ?4, last_updated_at = ?5 WHERE id = ?6",
        params![name, slug, desc, link, now, id],
    );
    (StatusCode::OK, Json(json!({ "message": "Project updated.", "slug": slug }))).into_response()
}

pub async fn delete_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let deleted = conn.execute("DELETE FROM projects WHERE id = ?1", params![id]).unwrap_or(0);
    if deleted == 0 {
        return json_err(StatusCode::NOT_FOUND, "Project not found.");
    }
    (StatusCode::OK, Json(json!({ "message": "Project deleted." }))).into_response()
}
