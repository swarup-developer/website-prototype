use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use rand::RngCore;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha512};

use crate::config::AppConfig;
use crate::db::DbPool;

type HmacSha256 = Hmac<Sha256>;
type HmacSha512 = Hmac<Sha512>;

const PBKDF2_ITERATIONS: u32 = 100_000;
const PBKDF2_KEY_LEN: usize = 64;
const SESSION_COOKIE_NAME: &str = "session_token";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionPayload {
    pub user_id: String,
    pub role: String,
    pub username: String,
    pub exp: i64,
}

/// PBKDF2-HMAC-SHA512 compatible with Node.js crypto.pbkdf2Sync(password, salt, 100000, 64, 'sha512').toString('hex')
pub fn hash_password(password: &str, salt: &str) -> String {
    let mut dk = [0u8; PBKDF2_KEY_LEN];
    let mut block_index = 1u32;
    let mut offset = 0usize;
    while offset < PBKDF2_KEY_LEN {
        let mut mac = HmacSha512::new_from_slice(password.as_bytes()).expect("HMAC accepts any key");
        mac.update(salt.as_bytes());
        mac.update(&block_index.to_be_bytes());
        let mut u = mac.finalize().into_bytes();
        let mut t = u;
        for _ in 1..PBKDF2_ITERATIONS {
            let mut m = HmacSha512::new_from_slice(password.as_bytes()).expect("HMAC accepts any key");
            m.update(&u);
            u = m.finalize().into_bytes();
            for (ti, ui) in t.iter_mut().zip(u.iter()) {
                *ti ^= *ui;
            }
        }
        let take = (PBKDF2_KEY_LEN - offset).min(64);
        dk[offset..offset + take].copy_from_slice(&t[..take]);
        offset += take;
        block_index += 1;
    }
    hex::encode(dk)
}

pub fn generate_salt() -> String {
    let mut bytes = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn generate_reset_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn sign_session(payload: &SessionPayload, secret: &str) -> String {
    let json = serde_json::to_vec(payload).expect("serialize session");
    let data = URL_SAFE_NO_PAD.encode(json);
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key");
    mac.update(data.as_bytes());
    let sig = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    format!("{data}.{sig}")
}

pub fn verify_session(token: &str, secret: &str) -> Option<SessionPayload> {
    let (data, sig) = token.split_once('.')?;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(data.as_bytes());
    let expected_sig = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    if !constant_time_eq(sig, &expected_sig) {
        return None;
    }
    let raw = URL_SAFE_NO_PAD.decode(data).ok()?;
    let payload: SessionPayload = serde_json::from_slice(&raw).ok()?;
    if payload.exp < Utc::now().timestamp() {
        return None;
    }
    Some(payload)
}

pub fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    for val in headers.get_all(COOKIE).iter() {
        if let Ok(s) = val.to_str() {
            for part in s.split(';') {
                let part = part.trim();
                if let Some((k, v)) = part.split_once('=') {
                    if k.trim() == name {
                        return Some(v.trim().to_string());
                    }
                }
            }
        }
    }
    None
}

pub fn build_session_cookie(token: &str, cfg: &AppConfig, remember_me: bool) -> HeaderValue {
    let max_age = if remember_me { 60 * 60 * 24 * 7 } else { 60 * 60 * 24 };
    let secure = if cfg.cookie_secure { "; Secure" } else { "" };
    let value = format!(
        "{SESSION_COOKIE_NAME}={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}{secure}"
    );
    HeaderValue::from_str(&value).expect("valid cookie header")
}

pub fn build_clear_cookie(cfg: &AppConfig) -> HeaderValue {
    let secure = if cfg.cookie_secure { "; Secure" } else { "" };
    let value = format!(
        "{SESSION_COOKIE_NAME}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{secure}"
    );
    HeaderValue::from_str(&value).expect("valid cookie header")
}

pub fn attach_cookie(mut headers: HeaderMap, cookie: HeaderValue) -> HeaderMap {
    headers.append(SET_COOKIE, cookie);
    headers
}

pub fn current_user(headers: &HeaderMap, cfg: &AppConfig, db: &DbPool) -> Option<SessionPayload> {
    let token = extract_cookie(headers, SESSION_COOKIE_NAME)?;
    let session = verify_session(&token, &cfg.session_secret)?;
    let conn = db.lock().ok()?;
    let db_role: String = conn
        .query_row(
            "SELECT role FROM users WHERE id = ?1",
            params![session.user_id],
            |row| row.get(0),
        )
        .optional()
        .ok()
        .flatten()?;
    if db_role != session.role {
        return None;
    }
    Some(session)
}

pub fn require_user(headers: &HeaderMap, cfg: &AppConfig, db: &DbPool) -> Result<SessionPayload, StatusCode> {
    current_user(headers, cfg, db).ok_or(StatusCode::UNAUTHORIZED)
}

pub fn require_admin(headers: &HeaderMap, cfg: &AppConfig, db: &DbPool) -> Result<SessionPayload, StatusCode> {
    let user = require_user(headers, cfg, db)?;
    if user.role != "admin" {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(user)
}

pub fn make_session_exp(remember_me: bool) -> i64 {
    let dur = if remember_me {
        Duration::days(7)
    } else {
        Duration::hours(24)
    };
    (Utc::now() + dur).timestamp()
}
