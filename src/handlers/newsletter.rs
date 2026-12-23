use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::Json;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::auth::{generate_reset_token, require_admin};
use crate::handlers::{json_err, load_settings, AppState};
use crate::util::{is_valid_email, new_id, now_iso, sanitize_short_string, strip_html};

#[derive(Deserialize)]
pub struct SubscribeRequest {
    pub email: String,
    #[serde(default)]
    pub name: String,
}

pub async fn subscribe(State(state): State<AppState>, Json(req): Json<SubscribeRequest>) -> Response {
    let email = req.email.trim().to_lowercase();
    let name = sanitize_short_string(&req.name, 100);
    if !is_valid_email(&email) {
        return json_err(StatusCode::BAD_REQUEST, "Please enter a valid email address.");
    }

    let now = now_iso();
    let unsub_token = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };

        let existing: Option<(String, String, i64)> = conn
            .query_row(
                "SELECT id, unsubscribe_token, is_active FROM newsletter_subscribers WHERE email = ?1",
                params![email],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .unwrap_or(None);

        if let Some((id, tok, is_active)) = existing {
            if is_active == 1 {
                return (
                    StatusCode::OK,
                    Json(json!({ "message": "You are already subscribed to email updates!" })),
                )
                    .into_response();
            }
            let _ = conn.execute(
                "UPDATE newsletter_subscribers SET is_active = 1, name = ?1, subscribed_at = ?2 WHERE id = ?3",
                params![if name.is_empty() { None } else { Some(name.as_str()) }, now, id],
            );
            tok
        } else {
            let id = new_id();
            let tok = generate_reset_token();
            if let Err(e) = conn.execute(
                "INSERT INTO newsletter_subscribers (id, email, name, unsubscribe_token, is_active, subscribed_at)
                 VALUES (?1, ?2, ?3, ?4, 1, ?5)",
                params![id, email, if name.is_empty() { None } else { Some(name.as_str()) }, tok, now],
            ) {
                return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Subscription failed: {e}"));
            }
            tok
        }
    };

    // Send a welcome email if SMTP is configured
    let base = state.cfg.site_url.trim_end_matches('/');
    let unsub_url = format!("{base}/api/newsletter/unsubscribe?token={unsub_token}");
    let settings = load_settings(&state.db);
    let greeting = if name.is_empty() {
        "Hello,".to_string()
    } else {
        format!("Hello {name},")
    };
    let html = format!(
        "<p>{greeting}</p>
         <p>Thank you for subscribing to blog updates from <strong>example.com</strong>! You'll receive an email whenever a new article is published.</p>
         <p style=\"font-size:12px;color:#64748b;\">You can <a href=\"{unsub_url}\">unsubscribe anytime</a> with one click.</p>"
    );
    let _ = state
        .integrations
        .send_email(settings.as_ref(), &email, "Welcome to Our Newsletter!", &html)
        .await;

    (
        StatusCode::CREATED,
        Json(json!({ "message": "Subscribed! You'll receive email updates when new blog posts are published." })),
    )
        .into_response()
}

pub async fn unsubscribe(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let token = q.get("token").map(|s| s.trim()).unwrap_or("");
    if token.is_empty() {
        return Html("<h1>Invalid Link</h1><p>Missing unsubscribe token.</p>".to_string()).into_response();
    }
    let changed = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        conn.execute(
            "UPDATE newsletter_subscribers SET is_active = 0 WHERE unsubscribe_token = ?1",
            params![token],
        )
        .unwrap_or(0)
    };
    if changed == 0 {
        return Html("<h1>Link Not Found</h1><p>This unsubscribe link is invalid or already removed.</p>".to_string())
            .into_response();
    }
    Html(
        "<!doctype html><html lang='en'><head><meta charset='utf-8'><title>Unsubscribed</title></head>
         <body style='font-family:sans-serif;max-width:520px;margin:60px auto;padding:24px;text-align:center;'>
         <h1>You've been unsubscribed</h1>
         <p>You will no longer receive newsletter emails from <strong>example.com</strong>.</p>
         <p><a href='/'>Back to Website</a></p></body></html>"
            .to_string(),
    )
    .into_response()
}

pub async fn list_subscribers(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let mut stmt = match conn.prepare(
        "SELECT id, email, name, is_active, subscribed_at FROM newsletter_subscribers ORDER BY subscribed_at DESC",
    ) {
        Ok(s) => s,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };
    let items: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "email": r.get::<_, String>(1)?,
                "name": r.get::<_, Option<String>>(2)?,
                "isActive": r.get::<_, i64>(3)? != 0,
                "subscribedAt": r.get::<_, String>(4)?
            }))
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default();
    let active_count = items.iter().filter(|i| i["isActive"].as_bool().unwrap_or(false)).count();
    (
        StatusCode::OK,
        Json(json!({ "subscribers": items, "total": items.len(), "active": active_count })),
    )
        .into_response()
}

pub async fn delete_subscriber(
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
    let deleted = conn
        .execute("DELETE FROM newsletter_subscribers WHERE id = ?1", params![id])
        .unwrap_or(0);
    if deleted == 0 {
        return json_err(StatusCode::NOT_FOUND, "Subscriber not found.");
    }
    (StatusCode::OK, Json(json!({ "message": "Subscriber removed." }))).into_response()
}

#[derive(Deserialize)]
pub struct SendNewsletterRequest {
    #[serde(default, rename = "blogId")]
    pub blog_id: Option<String>,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub html: String,
}

pub async fn send_newsletter(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SendNewsletterRequest>,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }

    let base = state.cfg.site_url.trim_end_matches('/');
    let (subject, body_html) = if let Some(bid) = req.blog_id.as_deref().filter(|s| !s.trim().is_empty()) {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        let blog: Option<(String, String, String)> = conn
            .query_row(
                "SELECT title, slug, content FROM blogs WHERE id = ?1",
                params![bid],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .unwrap_or(None);
        let Some((title, slug, content)) = blog else {
            return json_err(StatusCode::NOT_FOUND, "Selected blog post not found.");
        };
        let plain = strip_html(&content);
        let excerpt: String = plain.split_whitespace().take(60).collect::<Vec<_>>().join(" ");
        let url = format!("{base}/blogs/{slug}");
        let html = format!(
            "<h2>{title}</h2>
             <p>{excerpt}...</p>
             <p><a href=\"{url}\" style=\"display:inline-block;padding:10px 18px;background:#1a73e8;color:#fff;text-decoration:none;border-radius:6px;\">Read Full Article →</a></p>"
        );
        (format!("New Blog Post: {title}"), html)
    } else {
        if req.subject.trim().is_empty() || req.html.trim().is_empty() {
            return json_err(StatusCode::BAD_REQUEST, "Subject and message body are required.");
        }
        (req.subject.trim().to_string(), req.html.clone())
    };

    let recipients: Vec<(String, String)> = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        conn.prepare("SELECT email, unsubscribe_token FROM newsletter_subscribers WHERE is_active = 1")
            .ok()
            .and_then(|mut s| {
                s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                    .ok()
                    .map(|it| it.flatten().collect())
            })
            .unwrap_or_default()
    };

    if recipients.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "No active subscribers yet.");
    }

    let settings = load_settings(&state.db);
    let mut sent = 0usize;
    let mut failed = 0usize;

    for (email, tok) in &recipients {
        let unsub_url = format!("{base}/api/newsletter/unsubscribe?token={tok}");
        let full_html = format!(
            "{body_html}
             <hr style=\"border:0;border-top:1px solid #e2e8f0;margin:24px 0;\" />
             <p style=\"font-size:12px;color:#64748b;\">You received this email because you subscribed to updates on example.com. <a href=\"{unsub_url}\">Unsubscribe</a></p>"
        );
        match state
            .integrations
            .send_email(settings.as_ref(), email, &subject, &full_html)
            .await
        {
            Ok(()) => sent += 1,
            Err(e) => {
                eprintln!("Newsletter send failed for {email}: {e}");
                failed += 1;
            }
        }
    }

    (
        StatusCode::OK,
        Json(json!({
            "message": format!("Newsletter complete: {sent} sent, {failed} failed."),
            "sent": sent,
            "failed": failed,
            "total": recipients.len()
        })),
    )
        .into_response()
}
