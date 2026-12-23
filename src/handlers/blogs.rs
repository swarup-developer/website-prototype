use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::auth::{current_user, require_admin, require_user};
use crate::handlers::{json_err, load_settings, AppState};
use crate::util::{calculate_read_stats, generate_slug, new_id, now_iso, sanitize_html, strip_html};

fn row_to_blog(
    row: &rusqlite::Row<'_>,
    likes: i64,
    dislikes: i64,
) -> rusqlite::Result<Value> {
    let id: String = row.get(0)?;
    let title: String = row.get(1)?;
    let slug: String = row.get(2)?;
    let content: String = row.get(3)?;
    let author_id: String = row.get(4)?;
    let author_name: String = row.get(5)?;
    let status: String = row.get(6)?;
    let rejection_reason: Option<String> = row.get(7)?;
    let categories_json: String = row.get(8)?;
    let tags_json: String = row.get(9)?;
    let created_at: String = row.get(10)?;
    let last_updated_at: String = row.get(11)?;
    let publish_date: Option<String> = row.get(12)?;
    let published_at: Option<String> = row.get(13)?;

    let categories: Value = serde_json::from_str(&categories_json).unwrap_or_else(|_| json!([]));
    let tags: Value = serde_json::from_str(&tags_json).unwrap_or_else(|_| json!([]));
    let (word_count, reading_time) = calculate_read_stats(&content);
    let plain_text = strip_html(&content);
    let excerpt_words: Vec<&str> = plain_text.split_whitespace().take(30).collect();
    let excerpt = if excerpt_words.len() >= 30 {
        format!("{}...", excerpt_words.join(" "))
    } else {
        excerpt_words.join(" ")
    };
    let total = likes + dislikes;
    let helpful_percentage = if total > 0 {
        ((likes as f64 / total as f64) * 100.0).round() as i64
    } else {
        0
    };

    Ok(json!({
        "id": id,
        "title": title,
        "slug": slug,
        "content": content,
        "excerpt": excerpt,
        "authorId": author_id,
        "authorName": author_name,
        "status": status,
        "rejectionReason": rejection_reason,
        "categories": categories,
        "tags": tags,
        "createdAt": created_at,
        "lastUpdatedAt": last_updated_at,
        "publishDate": publish_date,
        "publishedAt": published_at,
        "wordCount": word_count,
        "readingTime": reading_time,
        "likes": likes,
        "dislikes": dislikes,
        "helpfulPercentage": helpful_percentage
    }))
}

fn feedback_counts(conn: &rusqlite::Connection) -> HashMap<String, (i64, i64)> {
    let mut map: HashMap<String, (i64, i64)> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT blog_id, SUM(CASE WHEN is_liked = 1 THEN 1 ELSE 0 END), SUM(CASE WHEN is_liked = 0 THEN 1 ELSE 0 END)
         FROM blog_feedback GROUP BY blog_id",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))) {
            for item in rows.flatten() {
                map.insert(item.0, (item.1, item.2));
            }
        }
    }
    map
}

pub async fn list_public(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let counts = feedback_counts(&conn);
    let now = now_iso();
    let category_filter = q.get("category").map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty() && s != "all");
    let search_filter = q.get("q").map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());

    let preview = q.get("preview").is_some_and(|value| value == "home");
    let mut stmt = match conn.prepare(
        "SELECT id, title, slug, content, author_id, author_name, status, rejection_reason,
                categories_json, tags_json, created_at, last_updated_at, publish_date, published_at
         FROM blogs
         WHERE status = 'approved' AND (published_at IS NULL OR published_at <= ?1)
         ORDER BY COALESCE(published_at, created_at) DESC, id DESC LIMIT ?2",
    ) {
        Ok(s) => s,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };

    let rows = match stmt.query_map(params![now, if preview { 5 } else { -1 }], |r| {
        let id: String = r.get(0)?;
        let (l, d) = counts.get(&id).copied().unwrap_or((0, 0));
        row_to_blog(r, l, d)
    }) {
        Ok(r) => r,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };

    let mut items = Vec::new();
    for item in rows.flatten() {
        if let Some(ref cat) = category_filter {
            let matches = item
                .get("categories")
                .and_then(|c| c.as_array())
                .map(|arr| arr.iter().any(|v| v.as_str().map(|s| s.to_lowercase() == *cat).unwrap_or(false)))
                .unwrap_or(false);
            if !matches {
                continue;
            }
        }
        if let Some(ref term) = search_filter {
            let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
            let content = item.get("content").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
            if !title.contains(term) && !content.contains(term) {
                continue;
            }
        }
        if preview {
            items.push(json!({
                "title": item["title"], "slug": item["slug"], "excerpt": item["excerpt"],
                "publishedAt": item["publishedAt"], "createdAt": item["createdAt"],
                "likes": item["likes"]
            }));
        } else {
            items.push(item);
        }
    }

    if q.get("sort").map(|s| s == "top").unwrap_or(false) {
        items.sort_by(|a, b| {
            let la = a.get("likes").and_then(|v| v.as_i64()).unwrap_or(0);
            let lb = b.get("likes").and_then(|v| v.as_i64()).unwrap_or(0);
            lb.cmp(&la)
        });
    }

    if let Some(lim) = q.get("limit").and_then(|v| v.parse::<usize>().ok()) {
        items.truncate(lim.min(100));
    }

    (StatusCode::OK, Json(Value::Array(items))).into_response()
}

pub async fn get_public_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Response {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let now = now_iso();
    let counts = feedback_counts(&conn);

    let blog = conn
        .query_row(
            "SELECT id, title, slug, content, author_id, author_name, status, rejection_reason,
                    categories_json, tags_json, created_at, last_updated_at, publish_date, published_at
             FROM blogs
             WHERE slug = ?1 AND status = 'approved' AND (published_at IS NULL OR published_at <= ?2)
             LIMIT 1",
            params![slug, now],
            |r| {
                let id: String = r.get(0)?;
                let (l, d) = counts.get(&id).copied().unwrap_or((0, 0));
                row_to_blog(r, l, d)
            },
        )
        .optional()
        .unwrap_or(None);

    match blog {
        Some(b) => (StatusCode::OK, Json(b)).into_response(),
        None => json_err(StatusCode::NOT_FOUND, "Blog not found."),
    }
}

pub async fn list_blogs(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&headers, &state.cfg, &state.db) {
        Ok(u) => u,
        Err(code) => return json_err(code, "Unauthorized"),
    };

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let counts = feedback_counts(&conn);

    let sql = if user.role == "admin" {
        "SELECT id, title, slug, content, author_id, author_name, status, rejection_reason,
                categories_json, tags_json, created_at, last_updated_at, publish_date, published_at
         FROM blogs ORDER BY last_updated_at DESC"
    } else {
        "SELECT id, title, slug, content, author_id, author_name, status, rejection_reason,
                categories_json, tags_json, created_at, last_updated_at, publish_date, published_at
         FROM blogs WHERE author_id = ?1 ORDER BY last_updated_at DESC"
    };

    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };

    let items: Vec<Value> = if user.role == "admin" {
        stmt.query_map([], |r| {
            let id: String = r.get(0)?;
            let (l, d) = counts.get(&id).copied().unwrap_or((0, 0));
            row_to_blog(r, l, d)
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default()
    } else {
        stmt.query_map(params![user.user_id], |r| {
            let id: String = r.get(0)?;
            let (l, d) = counts.get(&id).copied().unwrap_or((0, 0));
            row_to_blog(r, l, d)
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default()
    };

    (StatusCode::OK, Json(Value::Array(items))).into_response()
}

pub async fn get_blog_by_id(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let user = match require_user(&headers, &state.cfg, &state.db) {
        Ok(u) => u,
        Err(code) => return json_err(code, "Unauthorized"),
    };
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let counts = feedback_counts(&conn);

    let blog = conn
        .query_row(
            "SELECT id, title, slug, content, author_id, author_name, status, rejection_reason,
                    categories_json, tags_json, created_at, last_updated_at, publish_date, published_at
             FROM blogs WHERE id = ?1",
            params![id],
            |r| {
                let bid: String = r.get(0)?;
                let (l, d) = counts.get(&bid).copied().unwrap_or((0, 0));
                row_to_blog(r, l, d)
            },
        )
        .optional()
        .unwrap_or(None);

    let Some(b) = blog else {
        return json_err(StatusCode::NOT_FOUND, "Blog not found.");
    };

    if user.role != "admin" && b.get("authorId").and_then(|v| v.as_str()) != Some(&user.user_id) {
        return json_err(StatusCode::FORBIDDEN, "Forbidden");
    }

    (StatusCode::OK, Json(b)).into_response()
}

fn parse_categories(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::String(s)) if !s.trim().is_empty() => vec![s.trim().to_string()],
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|i| i.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect(),
        _ => vec![],
    }
}

fn parse_tags(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::String(s)) => s
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect(),
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|i| i.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect(),
        _ => vec![],
    }
}

pub async fn create_blog(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let user = match require_user(&headers, &state.cfg, &state.db) {
        Ok(u) => u,
        Err(code) => return json_err(code, "Unauthorized"),
    };

    let title = body.get("title").and_then(|v| v.as_str()).unwrap_or("").trim();
    let content = body.get("content").and_then(|v| v.as_str()).unwrap_or("");
    if title.is_empty() || content.trim().is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Title and content are required.");
    }

    let save_as_draft = body.get("saveAsDraft").and_then(|v| v.as_bool()).unwrap_or(false);
    let publish_date = body
        .get("publishDate")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let now = now_iso();
    let (status, published_at) = if save_as_draft {
        ("draft".to_string(), None)
    } else if user.role == "admin" {
        let pub_at = publish_date.clone().unwrap_or_else(|| now.clone());
        ("approved".to_string(), Some(pub_at))
    } else {
        ("pending".to_string(), None)
    };

    let id = new_id();
    let slug = generate_slug(title);
    let safe_content = sanitize_html(content);
    let categories = parse_categories(body.get("categories"));
    let tags = parse_tags(body.get("tags"));

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };

    if let Err(e) = conn.execute(
        "INSERT INTO blogs (id, title, slug, content, author_id, author_name, status, rejection_reason,
                            categories_json, tags_json, created_at, last_updated_at, publish_date, published_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8, ?9, ?10, ?10, ?11, ?12)",
        params![
            id,
            title,
            slug,
            safe_content,
            user.user_id,
            user.username,
            status,
            serde_json::to_string(&categories).unwrap_or_else(|_| "[]".to_string()),
            serde_json::to_string(&tags).unwrap_or_else(|_| "[]".to_string()),
            now,
            publish_date,
            published_at
        ],
    ) {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Failed to create blog: {e}"));
    }

    (
        StatusCode::CREATED,
        Json(json!({ "message": "Blog created successfully.", "id": id, "slug": slug, "status": status })),
    )
        .into_response()
}

pub async fn update_blog(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let user = match require_user(&headers, &state.cfg, &state.db) {
        Ok(u) => u,
        Err(code) => return json_err(code, "Unauthorized"),
    };

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };

    let existing: Option<(String, String, String, String, String, String, String, Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT author_id, title, slug, content, status, categories_json, tags_json, publish_date, published_at
             FROM blogs WHERE id = ?1",
            params![id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                ))
            },
        )
        .optional()
        .unwrap_or(None);

    let Some((author_id, old_title, _old_slug, old_content, old_status, old_cats, old_tags, old_pub_date, old_pub_at)) = existing else {
        return json_err(StatusCode::NOT_FOUND, "Blog not found.");
    };

    if user.role != "admin" && author_id != user.user_id {
        return json_err(StatusCode::FORBIDDEN, "Forbidden");
    }

    let title = body.get("title").and_then(|v| v.as_str()).map(|s| s.trim().to_string()).unwrap_or(old_title);
    let slug = generate_slug(&title);
    let content = body
        .get("content")
        .and_then(|v| v.as_str())
        .map(sanitize_html)
        .unwrap_or(old_content);

    let categories_json = if body.get("categories").is_some() {
        serde_json::to_string(&parse_categories(body.get("categories"))).unwrap_or_else(|_| "[]".to_string())
    } else {
        old_cats
    };
    let tags_json = if body.get("tags").is_some() {
        serde_json::to_string(&parse_tags(body.get("tags"))).unwrap_or_else(|_| "[]".to_string())
    } else {
        old_tags
    };

    let publish_date = if body.get("publishDate").is_some() {
        body.get("publishDate")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    } else {
        old_pub_date
    };

    let save_as_draft = body.get("saveAsDraft").and_then(|v| v.as_bool());
    let now = now_iso();
    let status = if let Some(true) = save_as_draft {
        "draft".to_string()
    } else if user.role == "admin" {
        body.get("status")
            .and_then(|v| v.as_str())
            .filter(|s| ["draft", "pending", "approved", "rejected"].contains(s))
            .map(|s| s.to_string())
            .unwrap_or(old_status)
    } else if save_as_draft == Some(false) {
        "pending".to_string()
    } else {
        old_status
    };

    let published_at = if status == "approved" {
        publish_date.clone().or(old_pub_at).or_else(|| Some(now.clone()))
    } else {
        None
    };

    if let Err(e) = conn.execute(
        "UPDATE blogs SET title = ?1, slug = ?2, content = ?3, status = ?4, categories_json = ?5,
                          tags_json = ?6, publish_date = ?7, published_at = ?8, last_updated_at = ?9
         WHERE id = ?10",
        params![title, slug, content, status, categories_json, tags_json, publish_date, published_at, now, id],
    ) {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Failed to update blog: {e}"));
    }

    (StatusCode::OK, Json(json!({ "message": "Blog updated successfully.", "slug": slug, "status": status }))).into_response()
}

pub async fn delete_blog(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let user = match require_user(&headers, &state.cfg, &state.db) {
        Ok(u) => u,
        Err(code) => return json_err(code, "Unauthorized"),
    };

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };

    let author_id: Option<String> = conn
        .query_row("SELECT author_id FROM blogs WHERE id = ?1", params![id], |r| r.get(0))
        .optional()
        .unwrap_or(None);

    let Some(author_id) = author_id else {
        return json_err(StatusCode::NOT_FOUND, "Blog not found.");
    };

    if user.role != "admin" && author_id != user.user_id {
        return json_err(StatusCode::FORBIDDEN, "Forbidden");
    }

    let _ = conn.execute("DELETE FROM blogs WHERE id = ?1", params![id]);
    (StatusCode::OK, Json(json!({ "message": "Blog deleted." }))).into_response()
}

#[derive(Deserialize)]
pub struct StatusUpdate {
    pub status: String,
    #[serde(default, rename = "rejectionReason")]
    pub rejection_reason: Option<String>,
}

pub async fn update_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<StatusUpdate>,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    if !["draft", "pending", "approved", "rejected"].contains(&req.status.as_str()) {
        return json_err(StatusCode::BAD_REQUEST, "Invalid status.");
    }

    let now = now_iso();
    let author_info: Option<(String, String)> = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };

        let info = conn
            .query_row(
                "SELECT b.title, u.email FROM blogs b LEFT JOIN users u ON b.author_id = u.id WHERE b.id = ?1",
                params![id],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?.unwrap_or_default())),
            )
            .optional()
            .unwrap_or(None);

        let published_at: Option<String> = if req.status == "approved" {
            Some(now.clone())
        } else {
            None
        };

        let changed = conn
            .execute(
                "UPDATE blogs SET status = ?1, rejection_reason = ?2, published_at = COALESCE(?3, published_at), last_updated_at = ?4 WHERE id = ?5",
                params![req.status, req.rejection_reason, published_at, now, id],
            )
            .unwrap_or(0);
        if changed == 0 {
            return json_err(StatusCode::NOT_FOUND, "Blog not found.");
        }
        info
    };

    if req.status == "rejected" {
        if let (Some((title, email)), Some(reason)) = (author_info, req.rejection_reason.as_deref()) {
            if !email.is_empty() {
                let settings = load_settings(&state.db);
                let html = format!(
                    "<p>Hello,</p><p>Unfortunately, your blog post \"<strong>{title}</strong>\" was not approved.</p><p><strong>Reason:</strong> {reason}</p>"
                );
                let _ = state
                    .integrations
                    .send_email(settings.as_ref(), &email, &format!("Update on your blog post: \"{title}\""), &html)
                    .await;
            }
        }
    }

    (StatusCode::OK, Json(json!({ "message": "Status updated." }))).into_response()
}

pub async fn get_categories(State(state): State<AppState>) -> Response {
    let settings = load_settings(&state.db);
    let cats = settings
        .as_ref()
        .and_then(|s| s.get("blogCategories"))
        .cloned()
        .unwrap_or_else(|| json!(["Accessibility", "Web Development", "AI & Automation", "Audio Games", "Tutorials", "News"]));
    (StatusCode::OK, Json(cats)).into_response()
}

#[derive(Deserialize)]
pub struct FeedbackRequest {
    #[serde(rename = "isLiked")]
    pub is_liked: bool,
    #[serde(default, rename = "userIdentifier")]
    pub user_identifier: Option<String>,
}

pub async fn submit_feedback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<FeedbackRequest>,
) -> Response {
    let ident = req
        .user_identifier
        .filter(|s| !s.trim().is_empty())
        .or_else(|| current_user(&headers, &state.cfg, &state.db).map(|u| u.user_id))
        .unwrap_or_else(|| {
            headers
                .get("x-forwarded-for")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("anon")
                .to_string()
        });

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let liked_int: i64 = if req.is_liked { 1 } else { 0 };
    let now = now_iso();
    let fid = new_id();

    let _ = conn.execute(
        "INSERT INTO blog_feedback (id, blog_id, user_identifier, is_liked, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(blog_id, user_identifier) DO UPDATE SET is_liked = excluded.is_liked",
        params![fid, id, ident, liked_int, now],
    );

    let (likes, dislikes): (i64, i64) = conn
        .query_row(
            "SELECT COALESCE(SUM(CASE WHEN is_liked = 1 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN is_liked = 0 THEN 1 ELSE 0 END), 0)
             FROM blog_feedback WHERE blog_id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap_or((0, 0));

    (StatusCode::OK, Json(json!({ "likes": likes, "dislikes": dislikes }))).into_response()
}

pub async fn fix_slugs(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };

    let rows: Vec<(String, String, String)> = conn
        .prepare("SELECT id, title, slug FROM blogs")
        .ok()
        .and_then(|mut s| {
            s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .ok()
                .map(|it| it.flatten().collect())
        })
        .unwrap_or_default();

    let mut updated = 0usize;
    for (id, title, slug) in rows {
        let desired = generate_slug(&title);
        if slug.is_empty() || slug != desired {
            let _ = conn.execute("UPDATE blogs SET slug = ?1 WHERE id = ?2", params![desired, id]);
            updated += 1;
        }
    }

    (StatusCode::OK, Json(json!({ "message": format!("Updated {updated} blog slugs."), "updated": updated }))).into_response()
}

pub async fn get_related(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Response {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let now = now_iso();
    let current: Option<(String, String, String)> = conn
        .query_row(
            "SELECT id, categories_json, tags_json FROM blogs WHERE slug = ?1 AND status = 'approved' LIMIT 1",
            params![slug],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .unwrap_or(None);

    let Some((cur_id, cur_cats_json, cur_tags_json)) = current else {
        return (StatusCode::OK, Json(json!([]))).into_response();
    };
    let cur_cats: Vec<String> = serde_json::from_str(&cur_cats_json).unwrap_or_default();
    let cur_tags: Vec<String> = serde_json::from_str(&cur_tags_json).unwrap_or_default();
    let counts = feedback_counts(&conn);

    let mut stmt = match conn.prepare(
        "SELECT id, title, slug, content, author_id, author_name, status, rejection_reason,
                categories_json, tags_json, created_at, last_updated_at, publish_date, published_at
         FROM blogs
         WHERE id != ?1 AND status = 'approved' AND (published_at IS NULL OR published_at <= ?2)
         ORDER BY COALESCE(published_at, created_at) DESC
         LIMIT 20",
    ) {
        Ok(s) => s,
        Err(_) => return (StatusCode::OK, Json(json!([]))).into_response(),
    };

    let all: Vec<Value> = stmt
        .query_map(params![cur_id, now], |r| {
            let id: String = r.get(0)?;
            let (l, d) = counts.get(&id).copied().unwrap_or((0, 0));
            row_to_blog(r, l, d)
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default();

    let mut matched = Vec::new();
    let mut fallback = Vec::new();
    for b in all {
        let cats: Vec<String> = b.get("categories").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
        let tags: Vec<String> = b.get("tags").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
        let shares = cats.iter().any(|c| cur_cats.contains(c)) || tags.iter().any(|t| cur_tags.contains(t));
        if shares {
            matched.push(b);
        } else {
            fallback.push(b);
        }
    }
    matched.extend(fallback);
    matched.truncate(3);

    (StatusCode::OK, Json(Value::Array(matched))).into_response()
}

pub async fn get_adjacent(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Response {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let now = now_iso();
    let cur_pub: Option<String> = conn
        .query_row(
            "SELECT COALESCE(published_at, created_at) FROM blogs WHERE slug = ?1 AND status = 'approved' LIMIT 1",
            params![slug],
            |r| r.get(0),
        )
        .optional()
        .unwrap_or(None);

    let Some(cur_pub) = cur_pub else {
        return (StatusCode::OK, Json(json!({ "prev": null, "next": null }))).into_response();
    };

    let prev = conn
        .query_row(
            "SELECT slug, title FROM blogs
             WHERE status = 'approved' AND (published_at IS NULL OR published_at <= ?1)
               AND COALESCE(published_at, created_at) < ?2
             ORDER BY COALESCE(published_at, created_at) DESC LIMIT 1",
            params![now, cur_pub],
            |r| Ok(json!({ "slug": r.get::<_, String>(0)?, "title": r.get::<_, String>(1)? })),
        )
        .optional()
        .unwrap_or(None);

    let next = conn
        .query_row(
            "SELECT slug, title FROM blogs
             WHERE status = 'approved' AND (published_at IS NULL OR published_at <= ?1)
               AND COALESCE(published_at, created_at) > ?2
             ORDER BY COALESCE(published_at, created_at) ASC LIMIT 1",
            params![now, cur_pub],
            |r| Ok(json!({ "slug": r.get::<_, String>(0)?, "title": r.get::<_, String>(1)? })),
        )
        .optional()
        .unwrap_or(None);

    (StatusCode::OK, Json(json!({ "prev": prev, "next": next }))).into_response()
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub async fn rss_feed(State(state): State<AppState>) -> Response {
    let base = state.cfg.site_url.trim_end_matches('/');
    let now = now_iso();
    let items_xml = if let Ok(conn) = state.db.lock() {
        let mut out = String::new();
        if let Ok(mut stmt) = conn.prepare(
            "SELECT title, slug, content, author_name, COALESCE(published_at, created_at)
             FROM blogs
             WHERE status = 'approved' AND (published_at IS NULL OR published_at <= ?1)
             ORDER BY COALESCE(published_at, created_at) DESC LIMIT 30",
        ) {
            if let Ok(rows) = stmt.query_map(params![now], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            }) {
                for (title, slug, content, author, pub_at) in rows.flatten() {
                    let plain = strip_html(&content);
                    let desc: String = plain.split_whitespace().take(45).collect::<Vec<_>>().join(" ");
                    let url = format!("{base}/blogs/{slug}");
                    out.push_str(&format!(
                        "<item><title>{}</title><link>{}</link><guid>{}</guid><author>{}</author><pubDate>{}</pubDate><description>{}</description></item>\n",
                        xml_escape(&title),
                        xml_escape(&url),
                        xml_escape(&url),
                        xml_escape(&author),
                        xml_escape(&pub_at),
                        xml_escape(&desc)
                    ));
                }
            }
        }
        out
    } else {
        String::new()
    };

    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel>\n<title>Your Name - Blog</title>\n<link>{base}/blogs</link>\n<description>Articles on software development, automation, and accessibility.</description>\n{items_xml}</channel></rss>"
    );

    (
        StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")],
        xml,
    )
        .into_response()
}

pub async fn sitemap_xml(State(state): State<AppState>) -> Response {
    let base = state.cfg.site_url.trim_end_matches('/');
    let mut urls: Vec<String> = vec![
        format!("{base}/"),
        format!("{base}/about"),
        format!("{base}/blogs"),
        format!("{base}/projects"),
        format!("{base}/courses"),
        format!("{base}/contact"),
        format!("{base}/privacy-policy"),
        format!("{base}/terms-and-conditions"),
        format!("{base}/refund-policy"),
        format!("{base}/shipping-cancellation-policy"),
        format!("{base}/accessibility-statement"),
    ];

    if let Ok(conn) = state.db.lock() {
        let now = now_iso();
        if let Ok(mut stmt) = conn.prepare(
            "SELECT slug FROM blogs WHERE status = 'approved' AND (published_at IS NULL OR published_at <= ?1)",
        ) {
            if let Ok(rows) = stmt.query_map(params![now], |r| r.get::<_, String>(0)) {
                for slug in rows.flatten() {
                    urls.push(format!("{base}/blogs/{slug}"));
                }
            }
        }
        if let Ok(mut stmt) = conn.prepare("SELECT slug FROM projects") {
            if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) {
                for slug in rows.flatten() {
                    urls.push(format!("{base}/projects/{slug}"));
                }
            }
        }
        if let Ok(mut stmt) = conn.prepare("SELECT slug FROM courses") {
            if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) {
                for slug in rows.flatten() {
                    urls.push(format!("{base}/courses/{slug}"));
                }
            }
        }
    }

    let body: String = urls
        .into_iter()
        .map(|u| format!("<url><loc>{}</loc></url>", xml_escape(&u)))
        .collect::<Vec<_>>()
        .join("\n");
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{body}\n</urlset>"
    );

    (
        StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        xml,
    )
        .into_response()
}

pub async fn get_trending_tags(State(state): State<AppState>) -> Response {
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    if let Ok(conn) = state.db.lock() {
        if let Ok(mut stmt) = conn.prepare("SELECT tags_json FROM blogs WHERE status = 'approved' AND (published_at IS NULL OR published_at <= ?1)") {
            if let Ok(rows) = stmt.query_map(params![now_iso()], |r| r.get::<_, String>(0)) {
                for raw in rows.flatten() {
                    if let Ok(tags) = serde_json::from_str::<Vec<String>>(&raw) {
                        for t in tags {
                            let clean = t.trim().to_lowercase();
                            if !clean.is_empty() {
                                *counts.entry(clean).or_insert(0) += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    let mut ranked: Vec<(String, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut out: Vec<String> = ranked.into_iter().map(|(t, _)| t).collect();

    // Curated developer / tech / accessibility trending tags appended if not already present
    const CURATED: &[&str] = &[
        "linux", "linux-mint", "windows", "rust", "svelte", "sveltekit",
        "web-development", "accessibility", "a11y", "screen-reader", "ai",
        "automation", "python", "javascript", "typescript", "tutorial",
        "open-source", "audio-games", "nvgt", "devops", "security",
        "cloud", "supabase", "sqlite", "performance", "productivity",
        "review", "guide", "news", "tips",
    ];
    for tag in CURATED {
        if !out.iter().any(|existing| existing == tag) {
            out.push((*tag).to_string());
        }
    }

    (StatusCode::OK, Json(json!(out))).into_response()
}
