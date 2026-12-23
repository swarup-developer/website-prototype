mod auth;
mod config;
mod db;
mod handlers;
mod integrations;
mod util;

use axum::http::{header, Method, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use rusqlite::params;
use serde_json::json;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

use crate::auth::{generate_salt, hash_password};
use crate::config::AppConfig;
use crate::db::init_db;
use crate::handlers::AppState;
use crate::integrations::Integrations;
use crate::util::{new_id, now_iso};

async fn health() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({ "status": "ok", "service": "website-prototype" })))
}

#[tokio::main]
async fn main() {
    let cfg = AppConfig::from_env();
    let db = init_db(&cfg.db_path).expect("failed to initialize SQLite database");

    // CLI utilities for safe admin bootstrapping / password reset via SSH
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 5 && args[1] == "--create-admin" {
        let email = args[2].trim().to_lowercase();
        let password = &args[3];
        let display_name = args[4].trim();
        let salt = generate_salt();
        let hashed = hash_password(password, &salt);
        let id = new_id();
        let now = now_iso();
        let conn = db.lock().expect("db lock");
        conn.execute(
            "INSERT INTO users (id, email, display_name, role, hashed_password, salt, created_at)
             VALUES (?1, ?2, ?3, 'admin', ?4, ?5, ?6)
             ON CONFLICT(email) DO UPDATE SET role='admin', hashed_password=excluded.hashed_password, salt=excluded.salt, display_name=excluded.display_name",
            params![id, email, display_name, hashed, salt, now],
        )
        .expect("failed to create/update admin user");
        println!("Admin user ready: {email} ({display_name})");
        return;
    }

    if args.len() >= 4 && args[1] == "--reset-password" {
        let email = args[2].trim().to_lowercase();
        let password = &args[3];
        let salt = generate_salt();
        let hashed = hash_password(password, &salt);
        let conn = db.lock().expect("db lock");
        let changed = conn
            .execute(
                "UPDATE users SET hashed_password = ?1, salt = ?2 WHERE email = ?3",
                params![hashed, salt, email],
            )
            .expect("failed to reset password");
        if changed == 0 {
            eprintln!("User not found: {email}");
            std::process::exit(1);
        }
        println!("Password reset successfully for: {email}");
        return;
    }

    if args.len() >= 2 && args[1] == "--create-setup-link" {
        let conn = db.lock().expect("db lock");
        let existing_completed: Option<String> = conn
            .query_row("SELECT completed_at FROM setup_state WHERE id = 1", [], |r| r.get(0))
            .ok()
            .flatten();
        let admin_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM users WHERE role = 'admin'", [], |r| r.get(0))
            .unwrap_or(0);
        if existing_completed.is_some() || admin_count > 0 {
            eprintln!("Setup is already permanently completed and locked.");
            std::process::exit(1);
        }
        let raw_token = crate::auth::generate_reset_token();
        let token_hash = crate::auth::hash_token(&raw_token);
        let now = now_iso();
        conn.execute(
            "INSERT INTO setup_state (id, token_hash, completed_at, created_at) VALUES (1, ?1, NULL, ?2)
             ON CONFLICT(id) DO UPDATE SET token_hash = excluded.token_hash",
            params![token_hash, now],
        )
        .expect("failed to save setup token");
        let base = cfg.site_url.trim_end_matches('/');
        println!("SETUP_URL={base}/setup?token={raw_token}");
        return;
    }

    let _ = std::fs::create_dir_all(&cfg.upload_dir);

    let state = AppState {
        integrations: Integrations::new(cfg.clone()),
        cfg: cfg.clone(),
        db,
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);

    let api = Router::new()
        .route("/health", get(health))
        .route("/tip-of-the-day", get(handlers::daily::tip_of_the_day))
        .route("/greeting", get(handlers::daily::greeting))
        // Auth & One-Time Setup
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/register", post(handlers::auth::register))
        .route("/auth/logout", post(handlers::auth::logout))
        .route("/auth/session", get(handlers::auth::session))
        .route("/auth/profile", get(handlers::auth::get_profile).put(handlers::auth::update_profile))
        .route("/auth/change-password", post(handlers::auth::change_password))
        .route("/auth/forgot-password", post(handlers::auth::forgot_password))
        .route("/auth/reset-password", post(handlers::auth::reset_password))
        .route("/auth/google/status", get(handlers::auth::google_status))
        .route("/auth/google", get(handlers::auth::google_start))
        .route("/auth/google/callback", get(handlers::auth::google_callback))
        .route("/auth/supabase/status", get(handlers::auth::supabase_auth_status))
        .route("/auth/supabase/google", get(handlers::auth::supabase_google_start))
        .route("/auth/supabase/session", post(handlers::auth::supabase_exchange_session))
        .route("/setup/status", get(handlers::auth::setup_status))
        .route("/setup/complete", post(handlers::auth::setup_complete))
        // Public Blogs & Feeds
        .route("/public/tip-of-the-day", get(handlers::tips::daily))
        .route("/public/blogs", get(handlers::blogs::list_public))
        .route("/public/blogs/:slug", get(handlers::blogs::get_public_by_slug))
        .route("/public/blogs/:slug/related", get(handlers::blogs::get_related))
        .route("/public/blogs/:slug/adjacent", get(handlers::blogs::get_adjacent))
        .route("/rss.xml", get(handlers::blogs::rss_feed))
        .route("/sitemap.xml", get(handlers::blogs::sitemap_xml))
        // Blogs (admin/author)
        .route("/blogs", get(handlers::blogs::list_blogs).post(handlers::blogs::create_blog))
        .route("/blogs/categories", get(handlers::blogs::get_categories))
        .route("/blogs/trending-tags", get(handlers::blogs::get_trending_tags))
        .route("/blogs/:id", get(handlers::blogs::get_blog_by_id).put(handlers::blogs::update_blog).delete(handlers::blogs::delete_blog))
        .route("/blogs/:id/status", post(handlers::blogs::update_status).put(handlers::blogs::update_status))
        .route("/blogs/:id/feedback", post(handlers::blogs::submit_feedback))
        // Projects
        .route("/projects", get(handlers::projects::list_projects).post(handlers::projects::create_project))
        .route("/projects/:id", get(handlers::projects::get_project).put(handlers::projects::update_project).delete(handlers::projects::delete_project))
        // Courses & Razorpay
        .route("/courses", get(handlers::courses::list_courses).post(handlers::courses::create_course))
        .route("/courses/temp-store", post(handlers::courses::temp_store_save).get(handlers::courses::temp_store_get))
        .route("/courses/create-payment-link", post(handlers::courses::create_payment_link))
        .route("/courses/submit", post(handlers::courses::submit_registration))
        .route("/courses/:id", get(handlers::courses::get_course).put(handlers::courses::update_course).delete(handlers::courses::delete_course))
        // Contact & Conversations
        .route("/contact", post(handlers::contact::submit_contact).get(handlers::contact::list_conversations))
        .route("/contact/:id", get(handlers::contact::get_conversation).delete(handlers::contact::delete_conversation))
        .route("/messages/reply", post(handlers::contact::reply_conversation))
        // Settings
        .route("/settings", get(handlers::admin::get_settings).post(handlers::admin::save_settings))
        .route("/admin/settings/test-supabase", post(handlers::admin::test_supabase))
        // Newsletter
        .route("/newsletter/subscribe", post(handlers::newsletter::subscribe))
        .route("/newsletter/unsubscribe", get(handlers::newsletter::unsubscribe))
        // Admin
        .route("/admin/users", get(handlers::admin::list_users).post(handlers::admin::create_user))
        .route("/admin/newsletter/subscribers", get(handlers::newsletter::list_subscribers))
        .route("/admin/newsletter/subscribers/:id", axum::routing::delete(handlers::newsletter::delete_subscriber))
        .route("/admin/newsletter/send", post(handlers::newsletter::send_newsletter))
        .route("/admin/users/:id", put(handlers::admin::update_user).delete(handlers::admin::delete_user))
        .route("/admin/users/:id/reset-password", post(handlers::admin::admin_reset_user_password))
        .route("/admin/registrations", get(handlers::admin::list_registrations))
        .route("/admin/registrations/:id", get(handlers::admin::get_registration).delete(handlers::admin::delete_registration))
        .route("/admin/blogs/fix-slugs", post(handlers::blogs::fix_slugs))
        .route("/admin/backup/export", get(handlers::admin::export_backup))
        .route("/admin/backup/restore", post(handlers::admin::restore_backup))
        .route("/admin/uploads", get(handlers::admin::list_uploads).post(handlers::admin::upload_file));

    let index_html = cfg.static_dir.join("index.html");
    let spa_service = ServeDir::new(&cfg.static_dir).fallback(ServeFile::new(index_html));
    let uploads_service = ServeDir::new(&cfg.upload_dir);

    let app = Router::new()
        .nest("/api", api)
        .nest_service("/uploads", uploads_service)
        .fallback_service(spa_service)
        .layer(cors)
        .with_state(state);

    let addr: SocketAddr = format!("{}:{}", cfg.bind_addr, cfg.port)
        .parse()
        .expect("invalid bind address");
    println!("website-prototype Rust server listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    axum::serve(listener, app).await.expect("server error");
}
