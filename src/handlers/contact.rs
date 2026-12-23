use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::auth::require_admin;
use crate::handlers::{json_err, load_settings, AppState};
use crate::util::{is_valid_email, new_id, now_iso, sanitize_short_string};

fn row_to_conversation(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    let msgs_str: String = r.get(4)?;
    let msgs: Value = serde_json::from_str(&msgs_str).unwrap_or_else(|_| json!([]));
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "userName": r.get::<_, String>(1)?,
        "userEmail": r.get::<_, String>(2)?,
        "subject": r.get::<_, Option<String>>(3)?,
        "messages": msgs,
        "isRead": r.get::<_, i64>(5)? != 0,
        "createdAt": r.get::<_, String>(6)?,
        "lastUpdatedAt": r.get::<_, String>(7)?
    }))
}

#[derive(Deserialize)]
pub struct ContactSubmission {
    #[serde(default)]
    pub name: String,
    pub email: String,
    #[serde(default)]
    pub subject: String,
    pub message: String,
}

pub async fn submit_contact(
    State(state): State<AppState>,
    Json(req): Json<ContactSubmission>,
) -> Response {
    let name = sanitize_short_string(&req.name, 100);
    let email = req.email.trim().to_lowercase();
    let subject = sanitize_short_string(&req.subject, 200);
    let message = req.message.trim();

    if !is_valid_email(&email) || message.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Valid email and message are required.");
    }

    let id = new_id();
    let now = now_iso();
    let msgs = json!([{
        "sender": "user",
        "text": message,
        "timestamp": now
    }]);

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    if let Err(e) = conn.execute(
        "INSERT INTO conversations (id, user_name, user_email, subject, messages_json, is_read, created_at, last_updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?6)",
        params![
            id,
            if name.is_empty() { "Visitor" } else { &name },
            email,
            if subject.is_empty() { None } else { Some(subject.as_str()) },
            msgs.to_string(),
            now
        ],
    ) {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Failed to save message: {e}"));
    }

    (StatusCode::CREATED, Json(json!({ "message": "Message sent successfully!", "id": id }))).into_response()
}

pub async fn list_conversations(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let mut stmt = match conn.prepare(
        "SELECT id, user_name, user_email, subject, messages_json, is_read, created_at, last_updated_at
         FROM conversations ORDER BY last_updated_at DESC",
    ) {
        Ok(s) => s,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };
    let items: Vec<Value> = stmt
        .query_map([], row_to_conversation)
        .map(|it| it.flatten().collect())
        .unwrap_or_default();
    (StatusCode::OK, Json(Value::Array(items))).into_response()
}

pub async fn get_conversation(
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
    let _ = conn.execute("UPDATE conversations SET is_read = 1 WHERE id = ?1", params![id]);
    let item = conn
        .query_row(
            "SELECT id, user_name, user_email, subject, messages_json, is_read, created_at, last_updated_at
             FROM conversations WHERE id = ?1",
            params![id],
            row_to_conversation,
        )
        .optional()
        .unwrap_or(None);
    match item {
        Some(c) => (StatusCode::OK, Json(c)).into_response(),
        None => json_err(StatusCode::NOT_FOUND, "Conversation not found."),
    }
}

pub async fn delete_conversation(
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
    let deleted = conn.execute("DELETE FROM conversations WHERE id = ?1", params![id]).unwrap_or(0);
    if deleted == 0 {
        return json_err(StatusCode::NOT_FOUND, "Conversation not found.");
    }
    (StatusCode::OK, Json(json!({ "message": "Conversation deleted." }))).into_response()
}

#[derive(Deserialize)]
pub struct ReplyRequest {
    #[serde(rename = "conversationId")]
    pub conversation_id: String,
    pub text: String,
}

pub async fn reply_conversation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ReplyRequest>,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let text = req.text.trim();
    if req.conversation_id.trim().is_empty() || text.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Conversation ID and reply text are required.");
    }

    let now = now_iso();
    let user_email: String = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        let row: Option<(String, String)> = conn
            .query_row(
                "SELECT user_email, messages_json FROM conversations WHERE id = ?1",
                params![req.conversation_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .unwrap_or(None);
        let Some((email, msgs_str)) = row else {
            return json_err(StatusCode::NOT_FOUND, "Conversation not found.");
        };
        let mut msgs: Vec<Value> = serde_json::from_str(&msgs_str).unwrap_or_default();
        msgs.push(json!({ "sender": "admin", "text": text, "timestamp": now }));
        let _ = conn.execute(
            "UPDATE conversations SET messages_json = ?1, is_read = 1, last_updated_at = ?2 WHERE id = ?3",
            params![serde_json::to_string(&msgs).unwrap_or_else(|_| "[]".to_string()), now, req.conversation_id],
        );
        email
    };

    let settings = load_settings(&state.db);
    let display_name = settings
        .as_ref()
        .and_then(|s| s.get("displayName"))
        .and_then(|v| v.as_str())
        .unwrap_or("Your Name");
    let html_text = text.replace('\n', "<br>");
    let html = format!("<p>Hello,</p><p>{html_text}</p><p>Best regards,<br>{display_name}</p>");

    let email_sent = state
        .integrations
        .send_email(
            settings.as_ref(),
            &user_email,
            &format!("Re: Your message to {display_name}"),
            &html,
        )
        .await
        .is_ok();

    (
        StatusCode::OK,
        Json(json!({
            "message": if email_sent { "Reply saved and emailed." } else { "Reply saved (SMTP not configured or failed to send)." },
            "emailSent": email_sent
        })),
    )
        .into_response()
}
