use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{Duration, Utc};
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::json;

use crate::auth::{
    attach_cookie, build_clear_cookie, build_session_cookie, constant_time_eq, current_user,
    generate_reset_token, generate_salt, hash_password, hash_token, make_session_exp,
    sign_session, SessionPayload,
};
use crate::handlers::{json_err, load_settings, AppState};
use crate::util::now_iso;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    #[serde(default, rename = "rememberMe")]
    pub remember_me: bool,
}

#[derive(Deserialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

#[derive(Deserialize)]
pub struct ResetPasswordRequest {
    pub token: String,
    #[serde(rename = "newPassword")]
    pub new_password: String,
}

pub async fn login(State(state): State<AppState>, Json(req): Json<LoginRequest>) -> Response {
    let email = req.email.trim().to_lowercase();
    if email.is_empty() || req.password.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Email and password are required.");
    }

    let user_opt: Option<(String, String, String, String, String)> = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        conn.query_row(
            "SELECT id, display_name, role, hashed_password, salt FROM users WHERE email = ?1",
            params![email],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()
        .unwrap_or(None)
    };

    let Some((user_id, display_name, role, stored_hash, salt)) = user_opt else {
        return json_err(StatusCode::UNAUTHORIZED, "Invalid email or password.");
    };

    let computed = hash_password(&req.password, &salt);
    if !constant_time_eq(&computed, &stored_hash) {
        return json_err(StatusCode::UNAUTHORIZED, "Invalid email or password.");
    }

    let payload = SessionPayload {
        user_id: user_id.clone(),
        role: role.clone(),
        username: display_name.clone(),
        exp: make_session_exp(req.remember_me),
    };
    let token = sign_session(&payload, &state.cfg.session_secret);
    let cookie = build_session_cookie(&token, &state.cfg, req.remember_me);
    let headers = attach_cookie(HeaderMap::new(), cookie);

    (
        StatusCode::OK,
        headers,
        Json(json!({
            "message": "Login successful",
            "user": {
                "id": user_id,
                "displayName": display_name,
                "role": role,
                "email": email
            }
        })),
    )
        .into_response()
}

pub async fn logout(State(state): State<AppState>) -> Response {
    let cookie = build_clear_cookie(&state.cfg);
    let headers = attach_cookie(HeaderMap::new(), cookie);
    (StatusCode::OK, headers, Json(json!({ "message": "Logged out" }))).into_response()
}

pub async fn session(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match current_user(&headers, &state.cfg, &state.db) {
        Some(user) => (
            StatusCode::OK,
            Json(json!({
                "loggedIn": true,
                "user": {
                    "id": user.user_id,
                    "username": user.username,
                    "role": user.role
                }
            })),
        )
            .into_response(),
        None => (
            StatusCode::OK,
            Json(json!({
                "loggedIn": false,
                "user": null
            })),
        )
            .into_response(),
    }
}

pub async fn forgot_password(
    State(state): State<AppState>,
    Json(req): Json<ForgotPasswordRequest>,
) -> Response {
    let email = req.email.trim().to_lowercase();
    if email.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Email is required.");
    }

    let user_opt: Option<(String, String)> = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        conn.query_row(
            "SELECT id, display_name FROM users WHERE email = ?1",
            params![email],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .unwrap_or(None)
    };

    // Always return success to avoid leaking which emails exist
    let generic_msg = "If that email is registered, a temporary password reset link has been sent.";

    let Some((user_id, display_name)) = user_opt else {
        return (StatusCode::OK, Json(json!({ "message": generic_msg }))).into_response();
    };

    let raw_token = generate_reset_token();
    let token_hash = hash_token(&raw_token);
    let expires_at = (Utc::now() + Duration::minutes(30)).to_rfc3339();
    let created_at = now_iso();

    {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        let _ = conn.execute(
            "INSERT INTO password_resets (token_hash, user_id, expires_at, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![token_hash, user_id, expires_at, created_at],
        );
    }

    let reset_url = format!(
        "{}/admin/reset-password?token={raw_token}",
        state.cfg.site_url.trim_end_matches('/')
    );
    let settings = load_settings(&state.db);
    let html = format!(
        "<p>Hello {display_name},</p>
         <p>A password reset was requested for your admin console account on <strong>example.com</strong>.</p>
         <p><a href=\"{reset_url}\">Click here to reset your password</a></p>
         <p>This temporary link expires in <strong>30 minutes</strong> and can only be used once.</p>
         <p>If you did not request this, you can safely ignore this email.</p>"
    );

    if let Err(err) = state
        .integrations
        .send_email(settings.as_ref(), &email, "Password Reset Link - Your Name", &html)
        .await
    {
        eprintln!("Password reset email could not be sent via SMTP: {err}");
    }

    (StatusCode::OK, Json(json!({ "message": generic_msg }))).into_response()
}

pub async fn reset_password(
    State(state): State<AppState>,
    Json(req): Json<ResetPasswordRequest>,
) -> Response {
    let token = req.token.trim();
    if token.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Reset token is required.");
    }
    if req.new_password.trim().len() < 8 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "New password must be at least 8 characters long.",
        );
    }

    let token_hash = hash_token(token);
    let now_ts = Utc::now();

    let row_opt: Option<(String, String, Option<String>)> = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        conn.query_row(
            "SELECT user_id, expires_at, used_at FROM password_resets WHERE token_hash = ?1",
            params![token_hash],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .unwrap_or(None)
    };

    let Some((user_id, expires_at, used_at)) = row_opt else {
        return json_err(StatusCode::BAD_REQUEST, "Invalid or expired reset link.");
    };

    if used_at.is_some() {
        return json_err(StatusCode::BAD_REQUEST, "This reset link has already been used.");
    }

    let expired = chrono::DateTime::parse_from_rfc3339(&expires_at)
        .map(|dt| dt.with_timezone(&Utc) < now_ts)
        .unwrap_or(true);
    if expired {
        return json_err(StatusCode::BAD_REQUEST, "This reset link has expired.");
    }

    let salt = generate_salt();
    let hashed = hash_password(&req.new_password, &salt);
    let used_ts = now_iso();

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    if conn
        .execute(
            "UPDATE users SET hashed_password = ?1, salt = ?2 WHERE id = ?3",
            params![hashed, salt, user_id],
        )
        .is_err()
    {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Failed to update password.");
    }
    let _ = conn.execute(
        "UPDATE password_resets SET used_at = ?1 WHERE token_hash = ?2",
        params![used_ts, token_hash],
    );

    (
        StatusCode::OK,
        Json(json!({ "message": "Password reset successfully. You can now log in." })),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
}

pub async fn register(State(state): State<AppState>, Json(req): Json<RegisterRequest>) -> Response {
    let email = req.email.trim().to_lowercase();
    let display_name = req.display_name.trim();
    if !crate::util::is_valid_email(&email) {
        return json_err(StatusCode::BAD_REQUEST, "Please enter a valid email address.");
    }
    if display_name.is_empty() || display_name.len() > 100 {
        return json_err(StatusCode::BAD_REQUEST, "Please enter your display name.");
    }
    if req.password.len() < 8 {
        return json_err(StatusCode::BAD_REQUEST, "Password must be at least 8 characters long.");
    }

    let id = crate::util::new_id();
    let salt = generate_salt();
    let hashed = hash_password(&req.password, &salt);
    let now = now_iso();

    {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        let exists: Option<String> = conn
            .query_row("SELECT id FROM users WHERE email = ?1", params![email], |r| r.get(0))
            .optional()
            .unwrap_or(None);
        if exists.is_some() {
            return json_err(StatusCode::CONFLICT, "An account with this email already exists.");
        }
        if let Err(e) = conn.execute(
            "INSERT INTO users (id, email, display_name, role, hashed_password, salt, created_at)
             VALUES (?1, ?2, ?3, 'author', ?4, ?5, ?6)",
            params![id, email, display_name, hashed, salt, now],
        ) {
            return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Registration failed: {e}"));
        }
    }

    let payload = SessionPayload {
        user_id: id.clone(),
        role: "author".to_string(),
        username: display_name.to_string(),
        exp: make_session_exp(true),
    };
    let token = sign_session(&payload, &state.cfg.session_secret);
    let cookie = build_session_cookie(&token, &state.cfg, true);
    let headers = attach_cookie(HeaderMap::new(), cookie);

    (
        StatusCode::CREATED,
        headers,
        Json(json!({
            "message": "Account created successfully!",
            "user": { "id": id, "email": email, "displayName": display_name, "role": "author" }
        })),
    )
        .into_response()
}

// ===== GOOGLE OAUTH 2.0 =====

pub async fn google_status(State(state): State<AppState>) -> Response {
    (StatusCode::OK, Json(json!({ "configured": state.cfg.google_configured() }))).into_response()
}

pub async fn google_start(State(state): State<AppState>) -> Response {
    let Some(client_id) = state.cfg.google_client_id.as_deref() else {
        return json_err(
            StatusCode::NOT_IMPLEMENTED,
            "Google Sign-In is not configured yet (add GOOGLE_CLIENT_ID and GOOGLE_CLIENT_SECRET to data/site.env).",
        );
    };
    let redirect_uri = format!("{}/api/auth/google/callback", state.cfg.site_url.trim_end_matches('/'));
    let oauth_state = generate_reset_token();
    let scope = "openid%20email%20profile";
    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}&access_type=online&prompt=select_account",
        url_encode(client_id),
        url_encode(&redirect_uri),
        scope,
        url_encode(&oauth_state)
    );
    let secure = if state.cfg.cookie_secure { "; Secure" } else { "" };
    let state_cookie = format!("oauth_state={oauth_state}; HttpOnly; SameSite=Lax; Path=/; Max-Age=600{secure}");
    let mut headers = HeaderMap::new();
    if let Ok(loc) = auth_url.parse() {
        headers.insert(axum::http::header::LOCATION, loc);
    } else {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Invalid OAuth redirect URL.");
    }
    if let Ok(sc) = state_cookie.parse() {
        headers.append(axum::http::header::SET_COOKIE, sc);
    }
    (StatusCode::FOUND, headers).into_response()
}

pub async fn google_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Response {
    let Some(client_id) = state.cfg.google_client_id.as_deref() else {
        return axum::response::Redirect::to("/login?error=google_not_configured").into_response();
    };
    let Some(client_secret) = state.cfg.google_client_secret.as_deref() else {
        return axum::response::Redirect::to("/login?error=google_not_configured").into_response();
    };
    let Some(code) = q.get("code") else {
        return axum::response::Redirect::to("/login?error=missing_code").into_response();
    };
    let Some(returned_state) = q.get("state") else {
        return axum::response::Redirect::to("/login?error=invalid_state").into_response();
    };
    let expected_state = crate::auth::extract_cookie(&headers, "oauth_state").unwrap_or_default();
    if !constant_time_eq(returned_state, &expected_state) {
        return axum::response::Redirect::to("/login?error=state_mismatch").into_response();
    }

    let redirect_uri = format!("{}/api/auth/google/callback", state.cfg.site_url.trim_end_matches('/'));
    let token_res = state
        .integrations
        .http
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", code.as_str()),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("redirect_uri", redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await;

    let Ok(resp) = token_res else {
        return axum::response::Redirect::to("/login?error=token_exchange_failed").into_response();
    };
    let Ok(token_json) = resp.json::<serde_json::Value>().await else {
        return axum::response::Redirect::to("/login?error=invalid_token_response").into_response();
    };
    let Some(access_token) = token_json.get("access_token").and_then(|v| v.as_str()) else {
        return axum::response::Redirect::to("/login?error=no_access_token").into_response();
    };

    let profile_res = state
        .integrations
        .http
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(access_token)
        .send()
        .await;
    let Ok(prof_resp) = profile_res else {
        return axum::response::Redirect::to("/login?error=profile_failed").into_response();
    };
    let Ok(profile) = prof_resp.json::<serde_json::Value>().await else {
        return axum::response::Redirect::to("/login?error=invalid_profile").into_response();
    };

    let email = profile.get("email").and_then(|v| v.as_str()).unwrap_or("").trim().to_lowercase();
    if email.is_empty() {
        return axum::response::Redirect::to("/login?error=no_email").into_response();
    }
    let display_name = profile
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Google User")
        .to_string();

    let (user_id, role, username) = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return axum::response::Redirect::to("/login?error=db_error").into_response(),
        };
        let existing: Option<(String, String, String)> = conn
            .query_row(
                "SELECT id, role, display_name FROM users WHERE email = ?1",
                params![email],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .unwrap_or(None);
        if let Some(found) = existing {
            found
        } else {
            let new_uid = crate::util::new_id();
            let salt = generate_salt();
            let random_pw = generate_reset_token();
            let hashed = hash_password(&random_pw, &salt);
            let now = now_iso();
            let _ = conn.execute(
                "INSERT INTO users (id, email, display_name, role, hashed_password, salt, created_at)
                 VALUES (?1, ?2, ?3, 'author', ?4, ?5, ?6)",
                params![new_uid, email, display_name, hashed, salt, now],
            );
            (new_uid, "author".to_string(), display_name)
        }
    };

    let payload = SessionPayload {
        user_id,
        role: role.clone(),
        username,
        exp: make_session_exp(true),
    };
    let session_tok = sign_session(&payload, &state.cfg.session_secret);
    let cookie = build_session_cookie(&session_tok, &state.cfg, true);
    let mut out_headers = HeaderMap::new();
    if let Ok(loc) = "/".parse() {
        out_headers.insert(axum::http::header::LOCATION, loc);
    }
    out_headers.append(axum::http::header::SET_COOKIE, cookie);
    (StatusCode::FOUND, out_headers).into_response()
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

// ===== ONE-TIME SELF-DESTRUCTING ADMIN SETUP =====

pub async fn setup_status(
    State(state): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Response {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };

    let completed: Option<String> = conn
        .query_row("SELECT completed_at FROM setup_state WHERE id = 1", [], |r| r.get(0))
        .optional()
        .unwrap_or(None)
        .flatten();

    let admin_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM users WHERE role = 'admin'", [], |r| r.get(0))
        .unwrap_or(0);

    if completed.is_some() || admin_count > 0 {
        return (
            StatusCode::GONE,
            Json(json!({ "available": false, "reason": "Setup has already been permanently completed and locked." })),
        )
            .into_response();
    }

    let token_hash: Option<String> = conn
        .query_row("SELECT token_hash FROM setup_state WHERE id = 1", [], |r| r.get(0))
        .optional()
        .unwrap_or(None)
        .flatten();

    let Some(expected_hash) = token_hash else {
        return (
            StatusCode::GONE,
            Json(json!({ "available": false, "reason": "No active setup link exists." })),
        )
            .into_response();
    };

    let supplied = q.get("token").map(|s| s.trim()).unwrap_or("");
    if supplied.is_empty() || !constant_time_eq(&hash_token(supplied), &expected_hash) {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "available": false, "reason": "Invalid setup token." })),
        )
            .into_response();
    }

    (StatusCode::OK, Json(json!({ "available": true }))).into_response()
}

#[derive(Deserialize)]
pub struct SetupCompleteRequest {
    pub token: String,
    pub email: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub password: String,
    #[serde(default, rename = "siteName")]
    pub site_name: Option<String>,
    #[serde(default, rename = "replyEmail")]
    pub reply_email: Option<String>,
}

pub async fn setup_complete(
    State(state): State<AppState>,
    Json(req): Json<SetupCompleteRequest>,
) -> Response {
    let email = req.email.trim().to_lowercase();
    let display_name = req.display_name.trim();
    if !crate::util::is_valid_email(&email) || display_name.is_empty() || req.password.len() < 8 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Valid email, display name, and password (min 8 chars) are required.",
        );
    }

    let supplied_hash = hash_token(req.token.trim());
    let now = now_iso();
    let admin_id = crate::util::new_id();
    let salt = generate_salt();
    let hashed = hash_password(&req.password, &salt);

    {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };

        let row: Option<(Option<String>, Option<String>)> = conn
            .query_row("SELECT token_hash, completed_at FROM setup_state WHERE id = 1", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()
            .unwrap_or(None);

        let admin_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM users WHERE role = 'admin'", [], |r| r.get(0))
            .unwrap_or(0);

        let Some((Some(expected_hash), None)) = row else {
            return json_err(StatusCode::GONE, "Setup link has already been permanently deactivated.");
        };
        if admin_count > 0 {
            return json_err(StatusCode::GONE, "Setup has already been permanently deactivated.");
        }
        if !constant_time_eq(&supplied_hash, &expected_hash) {
            return json_err(StatusCode::FORBIDDEN, "Invalid setup token.");
        }

        // Create the admin account
        if let Err(e) = conn.execute(
            "INSERT INTO users (id, email, display_name, role, hashed_password, salt, created_at)
             VALUES (?1, ?2, ?3, 'admin', ?4, ?5, ?6)",
            params![admin_id, email, display_name, hashed, salt, now],
        ) {
            return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Failed to create admin: {e}"));
        }

        // Optionally update initial site settings (query using existing conn lock to avoid deadlock!)
        if req.site_name.is_some() || req.reply_email.is_some() {
            let mut settings = conn
                .query_row(
                    "SELECT data_json FROM settings WHERE id_field = 'admin-config'",
                    [],
                    |r| r.get::<_, String>(0),
                )
                .ok()
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                .unwrap_or_else(|| json!({}));
            if let Some(obj) = settings.as_object_mut() {
                if let Some(sn) = req.site_name.filter(|s| !s.trim().is_empty()) {
                    obj.insert("displayName".into(), json!(sn.trim()));
                }
                if let Some(re) = req.reply_email.filter(|s| !s.trim().is_empty()) {
                    obj.insert("replyEmail".into(), json!(re.trim()));
                }
            }
            let _ = conn.execute(
                "INSERT INTO settings (id_field, data_json) VALUES ('admin-config', ?1)
                 ON CONFLICT(id_field) DO UPDATE SET data_json = excluded.data_json",
                params![settings.to_string()],
            );
        }

        // PERMANENTLY deactivate setup link (wipe token_hash and set completed_at forever)
        let _ = conn.execute(
            "UPDATE setup_state SET token_hash = NULL, completed_at = ?1 WHERE id = 1",
            params![now],
        );
    }

    // Automatically log in the new admin
    let payload = SessionPayload {
        user_id: admin_id.clone(),
        role: "admin".to_string(),
        username: display_name.to_string(),
        exp: make_session_exp(true),
    };
    let token = sign_session(&payload, &state.cfg.session_secret);
    let cookie = build_session_cookie(&token, &state.cfg, true);
    let headers = attach_cookie(HeaderMap::new(), cookie);

    (
        StatusCode::OK,
        headers,
        Json(json!({
            "message": "Setup complete! This setup link has been permanently deactivated.",
            "redirect": "/admin/dashboard"
        })),
    )
        .into_response()
}

// ===== SUPABASE AUTH (GOOGLE SIGN-IN) =====

pub async fn supabase_auth_status(State(state): State<AppState>) -> Response {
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

    let configured = url.is_some() && pub_key.is_some();
    (StatusCode::OK, Json(json!({ "configured": configured }))).into_response()
}

pub async fn supabase_google_start(State(state): State<AppState>) -> Response {
    let settings = load_settings(&state.db).unwrap_or_else(|| json!({}));
    let Some(base_url) = settings
        .get("supabaseUrl")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| s.starts_with("https://"))
    else {
        return json_err(
            StatusCode::NOT_IMPLEMENTED,
            "Supabase is not configured yet. Set Supabase URL and Publishable Key in Admin → Settings.",
        );
    };

    let redirect_to = format!("{}/login", state.cfg.site_url.trim_end_matches('/'));
    let auth_url = format!(
        "{base_url}/auth/v1/authorize?provider=google&redirect_to={}",
        url_encode(&redirect_to)
    );
    axum::response::Redirect::temporary(&auth_url).into_response()
}

#[derive(Deserialize)]
pub struct SupabaseSessionRequest {
    #[serde(rename = "accessToken")]
    pub access_token: String,
}

pub async fn supabase_exchange_session(
    State(state): State<AppState>,
    Json(req): Json<SupabaseSessionRequest>,
) -> Response {
    let token = req.access_token.trim();
    if token.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Missing Supabase access token.");
    }

    let settings = load_settings(&state.db).unwrap_or_else(|| json!({}));
    let (Some(base_url), Some(pub_key)) = (
        settings
            .get("supabaseUrl")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| s.starts_with("https://")),
        settings
            .get("supabasePublishableKey")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
    ) else {
        return json_err(StatusCode::NOT_IMPLEMENTED, "Supabase is not configured.");
    };

    // Verify token directly against Supabase Auth /auth/v1/user (never trust client-sent user metadata)
    let user_url = format!("{base_url}/auth/v1/user");
    let res = state
        .integrations
        .http
        .get(&user_url)
        .header("apikey", pub_key)
        .bearer_auth(token)
        .send()
        .await;

    let Ok(resp) = res else {
        return json_err(StatusCode::BAD_GATEWAY, "Could not reach Supabase Auth.");
    };
    if !resp.status().is_success() {
        return json_err(StatusCode::UNAUTHORIZED, "Invalid or expired Supabase session token.");
    }
    let Ok(profile) = resp.json::<serde_json::Value>().await else {
        return json_err(StatusCode::BAD_GATEWAY, "Invalid response from Supabase Auth.");
    };

    let email = profile
        .get("email")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if email.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Supabase user has no email address.");
    }

    let display_name = profile
        .get("user_metadata")
        .and_then(|m| m.get("full_name").or_else(|| m.get("name")))
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| email.split('@').next().unwrap_or("Member"))
        .to_string();

    let (user_id, role, username) = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        let existing: Option<(String, String, String)> = conn
            .query_row(
                "SELECT id, role, display_name FROM users WHERE email = ?1",
                params![email],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .unwrap_or(None);

        if let Some(found) = existing {
            found
        } else {
            let new_uid = crate::util::new_id();
            let salt = generate_salt();
            let random_pw = generate_reset_token();
            let hashed = hash_password(&random_pw, &salt);
            let now = now_iso();
            let _ = conn.execute(
                "INSERT INTO users (id, email, display_name, role, hashed_password, salt, created_at)
                 VALUES (?1, ?2, ?3, 'author', ?4, ?5, ?6)",
                params![new_uid, email, display_name, hashed, salt, now],
            );
            (new_uid, "author".to_string(), display_name)
        }
    };

    let payload = SessionPayload {
        user_id: user_id.clone(),
        role: role.clone(),
        username: username.clone(),
        exp: make_session_exp(true),
    };
    let session_tok = sign_session(&payload, &state.cfg.session_secret);
    let cookie = build_session_cookie(&session_tok, &state.cfg, true);
    let headers = attach_cookie(HeaderMap::new(), cookie);

    (
        StatusCode::OK,
        headers,
        Json(json!({
            "message": "Signed in with Google via Supabase!",
            "user": { "id": user_id, "email": email, "displayName": username, "role": role }
        })),
    )
        .into_response()
}

// ===== USER PROFILE =====

pub async fn get_profile(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match crate::auth::require_user(&headers, &state.cfg, &state.db) {
        Ok(u) => u,
        Err(code) => return json_err(code, "Please sign in first."),
    };
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let row: Option<(String, String, String, String, String)> = conn
        .query_row(
            "SELECT id, email, display_name, role, created_at FROM users WHERE id = ?1",
            params![user.user_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()
        .unwrap_or(None);

    match row {
        Some((id, email, display_name, role, created_at)) => (
            StatusCode::OK,
            Json(json!({
                "id": id,
                "email": email,
                "displayName": display_name,
                "role": role,
                "createdAt": created_at
            })),
        )
            .into_response(),
        None => json_err(StatusCode::NOT_FOUND, "Account not found."),
    }
}

#[derive(Deserialize)]
pub struct UpdateProfileRequest {
    #[serde(rename = "displayName")]
    pub display_name: String,
}

pub async fn update_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UpdateProfileRequest>,
) -> Response {
    let user = match crate::auth::require_user(&headers, &state.cfg, &state.db) {
        Ok(u) => u,
        Err(code) => return json_err(code, "Please sign in first."),
    };
    let name = crate::util::sanitize_short_string(&req.display_name, 100);
    if name.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Display name cannot be empty.");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let _ = conn.execute(
        "UPDATE users SET display_name = ?1 WHERE id = ?2",
        params![name, user.user_id],
    );
    (StatusCode::OK, Json(json!({ "message": "Profile updated!", "displayName": name }))).into_response()
}

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    #[serde(rename = "currentPassword")]
    pub current_password: String,
    #[serde(rename = "newPassword")]
    pub new_password: String,
}

pub async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ChangePasswordRequest>,
) -> Response {
    let user = match crate::auth::require_user(&headers, &state.cfg, &state.db) {
        Ok(u) => u,
        Err(code) => return json_err(code, "Please sign in first."),
    };
    if req.new_password.len() < 8 {
        return json_err(StatusCode::BAD_REQUEST, "New password must be at least 8 characters.");
    }
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let creds: Option<(String, String)> = conn
        .query_row(
            "SELECT hashed_password, salt FROM users WHERE id = ?1",
            params![user.user_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .unwrap_or(None);
    let Some((stored_hash, salt)) = creds else {
        return json_err(StatusCode::NOT_FOUND, "Account not found.");
    };
    if !constant_time_eq(&hash_password(&req.current_password, &salt), &stored_hash) {
        return json_err(StatusCode::UNAUTHORIZED, "Current password is incorrect.");
    }
    let new_salt = generate_salt();
    let new_hash = hash_password(&req.new_password, &new_salt);
    let _ = conn.execute(
        "UPDATE users SET hashed_password = ?1, salt = ?2 WHERE id = ?3",
        params![new_hash, new_salt, user.user_id],
    );
    (StatusCode::OK, Json(json!({ "message": "Password changed successfully!" }))).into_response()
}
