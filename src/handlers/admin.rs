use axum::extract::{Multipart, Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::auth::{current_user, generate_salt, hash_password, require_admin};
use crate::handlers::{json_err, load_settings, AppState};
use crate::util::{is_allowed_upload_ext, is_valid_email, new_id, now_iso, safe_filename, sanitize_short_string};

// ===== USERS =====

pub async fn list_users(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let mut stmt = match conn.prepare("SELECT id, email, display_name, role, created_at FROM users ORDER BY created_at DESC") {
        Ok(s) => s,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };
    let items: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "email": r.get::<_, String>(1)?,
                "displayName": r.get::<_, String>(2)?,
                "role": r.get::<_, String>(3)?,
                "createdAt": r.get::<_, String>(4)?
            }))
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default();
    (StatusCode::OK, Json(Value::Array(items))).into_response()
}

pub async fn create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let email = sanitize_short_string(body.get("email").and_then(|v| v.as_str()).unwrap_or(""), 120).to_lowercase();
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let display_name = sanitize_short_string(body.get("displayName").and_then(|v| v.as_str()).unwrap_or(""), 100);
    let role = body.get("userRole").or_else(|| body.get("role")).and_then(|v| v.as_str()).unwrap_or("author").trim();

    if !is_valid_email(&email) || password.len() < 8 || display_name.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Valid email, display name, and password (min 8 chars) are required.");
    }
    if role != "admin" && role != "author" {
        return json_err(StatusCode::BAD_REQUEST, "Invalid user role specified.");
    }

    let id = new_id();
    let salt = generate_salt();
    let hashed = hash_password(password, &salt);
    let now = now_iso();

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let exists: Option<String> = conn
        .query_row("SELECT id FROM users WHERE email = ?1", params![email], |r| r.get(0))
        .optional()
        .unwrap_or(None);
    if exists.is_some() {
        return json_err(StatusCode::CONFLICT, "Email already exists.");
    }

    if let Err(e) = conn.execute(
        "INSERT INTO users (id, email, display_name, role, hashed_password, salt, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![id, email, display_name, role, hashed, salt, now],
    ) {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Failed to create user: {e}"));
    }
    (StatusCode::CREATED, Json(json!({ "message": "User created successfully.", "id": id }))).into_response()
}

pub async fn update_user(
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
    let existing: Option<(String, String)> = conn
        .query_row("SELECT display_name, role FROM users WHERE id = ?1", params![id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .unwrap_or(None);
    let Some((old_name, old_role)) = existing else {
        return json_err(StatusCode::NOT_FOUND, "User not found.");
    };

    let display_name = body
        .get("displayName")
        .and_then(|v| v.as_str())
        .map(|s| sanitize_short_string(s, 100))
        .filter(|s| !s.is_empty())
        .unwrap_or(old_name);
    let role = body
        .get("userRole")
        .or_else(|| body.get("role"))
        .and_then(|v| v.as_str())
        .filter(|r| *r == "admin" || *r == "author")
        .map(|r| r.to_string())
        .unwrap_or(old_role);

    let _ = conn.execute(
        "UPDATE users SET display_name = ?1, role = ?2 WHERE id = ?3",
        params![display_name, role, id],
    );
    (StatusCode::OK, Json(json!({ "message": "User updated." }))).into_response()
}

pub async fn delete_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let admin = match require_admin(&headers, &state.cfg, &state.db) {
        Ok(u) => u,
        Err(code) => return json_err(code, "Forbidden"),
    };
    if admin.user_id == id {
        return json_err(StatusCode::BAD_REQUEST, "You cannot delete your own account.");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let deleted = conn.execute("DELETE FROM users WHERE id = ?1", params![id]).unwrap_or(0);
    if deleted == 0 {
        return json_err(StatusCode::NOT_FOUND, "User not found.");
    }
    (StatusCode::OK, Json(json!({ "message": "User deleted." }))).into_response()
}

pub async fn admin_reset_user_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    // FIXED: properly validate the signed session cookie & DB admin role!
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let new_password = body.get("newPassword").and_then(|v| v.as_str()).unwrap_or("");
    if new_password.trim().len() < 8 {
        return json_err(StatusCode::BAD_REQUEST, "New password must be at least 8 characters.");
    }

    let salt = generate_salt();
    let hashed = hash_password(new_password, &salt);
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let updated = conn
        .execute("UPDATE users SET hashed_password = ?1, salt = ?2 WHERE id = ?3", params![hashed, salt, id])
        .unwrap_or(0);
    if updated == 0 {
        return json_err(StatusCode::NOT_FOUND, "User not found.");
    }
    (StatusCode::OK, Json(json!({ "message": "Password reset successfully." }))).into_response()
}

// ===== REGISTRATIONS =====

pub async fn list_registrations(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let mut stmt = match conn.prepare(
        "SELECT id, course_title, payment_id, payment_link_id, form_data_json, amount_paid, created_at
         FROM registrations ORDER BY created_at DESC",
    ) {
        Ok(s) => s,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };
    let items: Vec<Value> = stmt
        .query_map([], |r| {
            let fd_str: String = r.get(4)?;
            let fd: Value = serde_json::from_str(&fd_str).unwrap_or_else(|_| json!({}));
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "courseTitle": r.get::<_, String>(1)?,
                "paymentId": r.get::<_, String>(2)?,
                "paymentLinkId": r.get::<_, Option<String>>(3)?,
                "formData": fd,
                "amountPaid": r.get::<_, f64>(5)?,
                "createdAt": r.get::<_, String>(6)?
            }))
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default();
    (StatusCode::OK, Json(Value::Array(items))).into_response()
}

pub async fn get_registration(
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
    let item = conn
        .query_row(
            "SELECT id, course_title, payment_id, payment_link_id, form_data_json, amount_paid, created_at
             FROM registrations WHERE id = ?1",
            params![id],
            |r| {
                let fd_str: String = r.get(4)?;
                let fd: Value = serde_json::from_str(&fd_str).unwrap_or_else(|_| json!({}));
                Ok(json!({
                    "id": r.get::<_, String>(0)?,
                    "courseTitle": r.get::<_, String>(1)?,
                    "paymentId": r.get::<_, String>(2)?,
                    "paymentLinkId": r.get::<_, Option<String>>(3)?,
                    "formData": fd,
                    "amountPaid": r.get::<_, f64>(5)?,
                    "createdAt": r.get::<_, String>(6)?
                }))
            },
        )
        .optional()
        .unwrap_or(None);
    match item {
        Some(v) => (StatusCode::OK, Json(v)).into_response(),
        None => json_err(StatusCode::NOT_FOUND, "Registration not found."),
    }
}

pub async fn delete_registration(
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
    let deleted = conn.execute("DELETE FROM registrations WHERE id = ?1", params![id]).unwrap_or(0);
    if deleted == 0 {
        return json_err(StatusCode::NOT_FOUND, "Registration not found.");
    }
    (StatusCode::OK, Json(json!({ "message": "Registration deleted." }))).into_response()
}

// ===== SETTINGS & INTEGRATIONS =====

const SECRET_FIELDS: &[&str] = &[
    "smtpUser",
    "smtpPass",
    "razorpayKeyId",
    "razorpayKeySecret",
    "googleClientId",
    "googleClientSecret",
    "supabaseSecretKey",
];

fn has_secret(val: Option<&Value>) -> bool {
    val.and_then(|v| v.as_str())
        .map(|s| !s.trim().is_empty() && s.trim() != "********")
        .unwrap_or(false)
}

pub async fn get_settings(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let is_admin = current_user(&headers, &state.cfg, &state.db)
        .map(|u| u.role == "admin")
        .unwrap_or(false);

    let data = load_settings(&state.db).unwrap_or_else(|| json!({}));

    if !is_admin {
        let public = json!({
            "displayName": data.get("displayName").cloned().unwrap_or_else(|| json!("Your Name")),
            "replyEmail": data.get("replyEmail").cloned().unwrap_or_else(|| json!("")),
            "blogCategories": data.get("blogCategories").cloned().unwrap_or_else(|| json!([]))
        });
        return (StatusCode::OK, Json(public)).into_response();
    }

    let mut out = data.clone();
    if let Some(obj) = out.as_object_mut() {
        let smtp_user_set = state.cfg.smtp_user.is_some() || has_secret(data.get("smtpUser"));
        let smtp_pass_set = state.cfg.smtp_pass.is_some() || has_secret(data.get("smtpPass"));
        let rzp_set = (state.cfg.razorpay_key_id.is_some() && state.cfg.razorpay_key_secret.is_some())
            || (has_secret(data.get("razorpayKeyId")) && has_secret(data.get("razorpayKeySecret")));
        let google_set = state.cfg.google_configured()
            || (has_secret(data.get("googleClientId")) && has_secret(data.get("googleClientSecret")));
        let supabase_url_set = has_secret(data.get("supabaseUrl"));
        let supabase_pub_set = has_secret(data.get("supabasePublishableKey"));
        let supabase_sec_set = has_secret(data.get("supabaseSecretKey"));

        // Never return raw secrets to the browser
        for field in SECRET_FIELDS {
            let is_env_set = match *field {
                "smtpUser" => state.cfg.smtp_user.is_some(),
                "smtpPass" => state.cfg.smtp_pass.is_some(),
                "razorpayKeyId" => state.cfg.razorpay_key_id.is_some(),
                "razorpayKeySecret" => state.cfg.razorpay_key_secret.is_some(),
                "googleClientId" => state.cfg.google_client_id.is_some(),
                "googleClientSecret" => state.cfg.google_client_secret.is_some(),
                _ => false,
            };
            let db_set = has_secret(data.get(*field));
            obj.insert((*field).to_string(), json!(if is_env_set || db_set { "********" } else { "" }));
        }

        obj.insert("smtpConfigured".into(), json!(smtp_user_set && smtp_pass_set));
        obj.insert("razorpayConfigured".into(), json!(rzp_set));
        obj.insert("googleConfigured".into(), json!(google_set));
        obj.insert("supabaseConfigured".into(), json!(supabase_url_set && supabase_pub_set));
        obj.insert("supabaseSecretConfigured".into(), json!(supabase_sec_set));
    }
    (StatusCode::OK, Json(out)).into_response()
}

pub async fn save_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut body): Json<Value>,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }

    let existing = load_settings(&state.db).unwrap_or_else(|| json!({}));
    if let Some(obj) = body.as_object_mut() {
        // Strip read-only computed flags
        for flag in [
            "smtpConfigured",
            "razorpayConfigured",
            "googleConfigured",
            "supabaseConfigured",
            "supabaseSecretConfigured",
        ] {
            obj.remove(flag);
        }

        // Preserve existing secrets when client sends empty string or masked placeholder
        for field in SECRET_FIELDS {
            let incoming = obj.get(*field).and_then(|v| v.as_str()).map(|s| s.trim());
            match incoming {
                Some("") | Some("********") | None => {
                    if let Some(prev) = existing.get(*field) {
                        obj.insert((*field).to_string(), prev.clone());
                    } else {
                        obj.remove(*field);
                    }
                }
                Some(new_val) => {
                    obj.insert((*field).to_string(), json!(new_val));
                }
            }
        }
    }

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let _ = conn.execute(
        "INSERT INTO settings (id_field, data_json) VALUES ('admin-config', ?1)
         ON CONFLICT(id_field) DO UPDATE SET data_json = excluded.data_json",
        params![body.to_string()],
    );
    (StatusCode::OK, Json(json!({ "message": "Settings saved successfully!" }))).into_response()
}

pub async fn test_supabase(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let settings = load_settings(&state.db).unwrap_or_else(|| json!({}));
    let url = settings
        .get("supabaseUrl")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| s.starts_with("https://"));
    let pub_key = settings
        .get("supabasePublishableKey")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let (Some(base_url), Some(api_key)) = (url, pub_key) else {
        return json_err(StatusCode::BAD_REQUEST, "Please save your Supabase Project URL (https://...) and Publishable Key first.");
    };

    let health_url = format!("{base_url}/auth/v1/health");
    let res = state
        .integrations
        .http
        .get(&health_url)
        .header("apikey", api_key)
        .send()
        .await;

    match res {
        Ok(r) if r.status().is_success() => {
            (StatusCode::OK, Json(json!({ "ok": true, "message": "Connected to Supabase successfully!" }))).into_response()
        }
        Ok(r) => json_err(StatusCode::BAD_GATEWAY, &format!("Supabase returned HTTP {}. Check your URL and Publishable Key.", r.status())),
        Err(e) => json_err(StatusCode::BAD_GATEWAY, &format!("Could not reach Supabase: {e}")),
    }
}

// ===== UPLOADS (S3/R2 or local disk) =====

pub async fn upload_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }

    let mut uploaded: Vec<Value> = Vec::new();
    while let Ok(Some(field)) = multipart.next_field().await {
        let orig_name = field.file_name().unwrap_or("upload.bin").to_string();
        if !is_allowed_upload_ext(&orig_name) {
            return json_err(StatusCode::BAD_REQUEST, "File type is not allowed.");
        }
        let content_type = field
            .content_type()
            .unwrap_or("application/octet-stream")
            .to_string();
        let bytes = match field.bytes().await {
            Ok(b) => b,
            Err(_) => return json_err(StatusCode::BAD_REQUEST, "Failed to read uploaded file."),
        };

        let safe_name = format!("{}-{}", chrono::Utc::now().timestamp_millis(), safe_filename(&orig_name));
        let _ = std::fs::create_dir_all(&state.cfg.upload_dir);
        let dest = state.cfg.upload_dir.join(&safe_name);
        if std::fs::write(&dest, &bytes).is_err() {
            return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Failed to save uploaded file.");
        }
        let storage = "local".to_string();
        let url = format!("/uploads/{safe_name}");

        let id = new_id();
        let now = now_iso();
        if let Ok(conn) = state.db.lock() {
            let _ = conn.execute(
                "INSERT INTO uploads (id, filename, storage, url, content_type, size_bytes, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![id, safe_name, storage, url, content_type, bytes.len() as i64, now],
            );
        }
        uploaded.push(json!({
            "id": id,
            "filename": safe_name,
            "storage": storage,
            "url": url,
            "sizeBytes": bytes.len()
        }));
    }

    if uploaded.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "No file uploaded.");
    }
    (StatusCode::CREATED, Json(json!({ "files": uploaded, "url": uploaded[0]["url"] }))).into_response()
}

pub async fn list_uploads(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let mut stmt = match conn.prepare("SELECT id, filename, storage, url, content_type, size_bytes, created_at FROM uploads ORDER BY created_at DESC") {
        Ok(s) => s,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };
    let items: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "filename": r.get::<_, String>(1)?,
                "storage": r.get::<_, String>(2)?,
                "url": r.get::<_, String>(3)?,
                "contentType": r.get::<_, Option<String>>(4)?,
                "sizeBytes": r.get::<_, i64>(5)?,
                "createdAt": r.get::<_, String>(6)?
            }))
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default();
    (StatusCode::OK, Json(Value::Array(items))).into_response()
}

// ===== BACKUP EXPORT & RESTORE (ZIP containing JSON dumps) =====

fn dump_table(conn: &rusqlite::Connection, sql: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let Ok(mut stmt) = conn.prepare(sql) else {
        return out;
    };
    let col_names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    if let Ok(rows) = stmt.query_map([], |row| {
        let mut map = serde_json::Map::new();
        for (i, name) in col_names.iter().enumerate() {
            let val: rusqlite::types::Value = row.get(i)?;
            let jv = match val {
                rusqlite::types::Value::Null => Value::Null,
                rusqlite::types::Value::Integer(n) => json!(n),
                rusqlite::types::Value::Real(f) => json!(f),
                rusqlite::types::Value::Text(s) => Value::String(s),
                rusqlite::types::Value::Blob(_) => Value::Null,
            };
            map.insert(name.clone(), jv);
        }
        Ok(Value::Object(map))
    }) {
        for r in rows.flatten() {
            out.push(r);
        }
    }
    out
}

pub async fn export_backup(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }

    let tables = [
        ("blogs", "SELECT * FROM blogs"),
        ("project", "SELECT * FROM projects"),
        ("courses", "SELECT * FROM courses"),
        ("users", "SELECT * FROM users"),
        ("settings", "SELECT * FROM settings"),
        ("registrations", "SELECT * FROM registrations"),
        ("conversations", "SELECT * FROM conversations"),
        ("blog_feedback", "SELECT * FROM blog_feedback"),
    ];

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };

        for (name, sql) in tables {
            let data = dump_table(&conn, sql);
            let json_bytes = serde_json::to_vec_pretty(&data).unwrap_or_else(|_| b"[]".to_vec());
            let _ = zip.start_file(format!("db_dump/{name}.json"), opts);
            let _ = zip.write_all(&json_bytes);
        }
        let _ = zip.finish();
    }

    let filename = format!("website_backup_{}.zip", chrono::Utc::now().format("%Y-%m-%d"));
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(CONTENT_TYPE, "application/zip".parse().unwrap());
    resp_headers.insert(
        CONTENT_DISPOSITION,
        format!("attachment; filename=\"{filename}\"").parse().unwrap(),
    );
    (StatusCode::OK, resp_headers, buf.into_inner()).into_response()
}

pub async fn restore_backup(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }

    let mut zip_bytes: Option<Vec<u8>> = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("backupFile") || field.file_name().is_some() {
            if let Ok(b) = field.bytes().await {
                zip_bytes = Some(b.to_vec());
                break;
            }
        }
    }
    let Some(bytes) = zip_bytes else {
        return json_err(StatusCode::BAD_REQUEST, "No backup ZIP file uploaded.");
    };

    let mut archive = match ZipArchive::new(Cursor::new(bytes)) {
        Ok(a) => a,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, &format!("Invalid ZIP file: {e}")),
    };

    let mut restored_counts = serde_json::Map::new();
    for i in 0..archive.len() {
        let Ok(mut file) = archive.by_index(i) else { continue };
        let name = file.name().to_string();
        if !name.starts_with("db_dump/") || !name.ends_with(".json") {
            continue;
        }
        let mut contents = String::new();
        if file.read_to_string(&mut contents).is_err() {
            continue;
        }
        let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&contents) else {
            continue;
        };
        let table = name
            .trim_start_matches("db_dump/")
            .trim_end_matches(".json");

        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => continue,
        };
        let mut count = 0usize;
        match table {
            "blogs" => {
                for item in items {
                    let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("");
                    if id.is_empty() || title.is_empty() { continue; }
                    let cats = item.get("categories_json").and_then(|v| v.as_str()).map(|s| s.to_string())
                        .or_else(|| item.get("categories").map(|v| v.to_string()))
                        .unwrap_or_else(|| "[]".to_string());
                    let tags = item.get("tags_json").and_then(|v| v.as_str()).map(|s| s.to_string())
                        .or_else(|| item.get("tags").map(|v| v.to_string()))
                        .unwrap_or_else(|| "[]".to_string());
                    let ok = conn.execute(
                        "INSERT OR REPLACE INTO blogs (id, title, slug, content, author_id, author_name, status, rejection_reason, categories_json, tags_json, created_at, last_updated_at, publish_date, published_at)
                         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                        params![
                            id,
                            title,
                            item.get("slug").and_then(|v| v.as_str()).unwrap_or(""),
                            item.get("content").and_then(|v| v.as_str()).unwrap_or(""),
                            item.get("author_id").or_else(|| item.get("authorId")).and_then(|v| v.as_str()).unwrap_or(""),
                            item.get("author_name").or_else(|| item.get("authorName")).and_then(|v| v.as_str()).unwrap_or("Admin"),
                            item.get("status").and_then(|v| v.as_str()).unwrap_or("draft"),
                            item.get("rejection_reason").or_else(|| item.get("rejectionReason")).and_then(|v| v.as_str()),
                            cats, tags,
                            item.get("created_at").or_else(|| item.get("createdAt")).and_then(|v| v.as_str()).unwrap_or(&now_iso()),
                            item.get("last_updated_at").or_else(|| item.get("lastUpdatedAt")).and_then(|v| v.as_str()).unwrap_or(&now_iso()),
                            item.get("publish_date").or_else(|| item.get("publishDate")).and_then(|v| v.as_str()),
                            item.get("published_at").or_else(|| item.get("publishedAt")).and_then(|v| v.as_str()),
                        ],
                    );
                    if ok.is_ok() { count += 1; }
                }
            }
            "project" | "projects" => {
                for item in items {
                    let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
                    let name_val = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    if id.is_empty() || name_val.is_empty() { continue; }
                    let ok = conn.execute(
                        "INSERT OR REPLACE INTO projects (id, name, slug, description, project_link, created_at, last_updated_at)
                         VALUES (?1,?2,?3,?4,?5,?6,?7)",
                        params![
                            id, name_val,
                            item.get("slug").and_then(|v| v.as_str()).unwrap_or(""),
                            item.get("description").and_then(|v| v.as_str()).unwrap_or(""),
                            item.get("project_link").or_else(|| item.get("projectLink")).and_then(|v| v.as_str()),
                            item.get("created_at").or_else(|| item.get("createdAt")).and_then(|v| v.as_str()).unwrap_or(&now_iso()),
                            item.get("last_updated_at").or_else(|| item.get("lastUpdatedAt")).and_then(|v| v.as_str()).unwrap_or(&now_iso()),
                        ],
                    );
                    if ok.is_ok() { count += 1; }
                }
            }
            "users" => {
                for item in items {
                    let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
                    let email = item.get("email").and_then(|v| v.as_str()).unwrap_or("");
                    if id.is_empty() || email.is_empty() { continue; }
                    let ok = conn.execute(
                        "INSERT OR REPLACE INTO users (id, email, display_name, role, hashed_password, salt, created_at)
                         VALUES (?1,?2,?3,?4,?5,?6,?7)",
                        params![
                            id,
                            email.to_lowercase(),
                            item.get("display_name").or_else(|| item.get("displayName")).and_then(|v| v.as_str()).unwrap_or("User"),
                            item.get("role").and_then(|v| v.as_str()).unwrap_or("author"),
                            item.get("hashed_password").or_else(|| item.get("hashedPassword")).and_then(|v| v.as_str()).unwrap_or(""),
                            item.get("salt").and_then(|v| v.as_str()).unwrap_or(""),
                            item.get("created_at").or_else(|| item.get("createdAt")).and_then(|v| v.as_str()).unwrap_or(&now_iso()),
                        ],
                    );
                    if ok.is_ok() { count += 1; }
                }
            }
            "settings" => {
                for item in items {
                    let id_field = item.get("id_field").and_then(|v| v.as_str()).unwrap_or("admin-config");
                    let data_json = item.get("data_json").and_then(|v| v.as_str()).map(|s| s.to_string())
                        .unwrap_or_else(|| item.to_string());
                    let ok = conn.execute(
                        "INSERT OR REPLACE INTO settings (id_field, data_json) VALUES (?1, ?2)",
                        params![id_field, data_json],
                    );
                    if ok.is_ok() { count += 1; }
                }
            }
            _ => {}
        }
        restored_counts.insert(table.to_string(), json!(count));
    }

    (StatusCode::OK, Json(json!({ "message": "Backup restored successfully.", "restored": restored_counts }))).into_response()
}
