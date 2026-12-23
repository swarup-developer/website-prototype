use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::{Arc, Mutex};

pub type DbPool = Arc<Mutex<Connection>>;

pub fn init_db(path: &Path) -> rusqlite::Result<DbPool> {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;
        PRAGMA busy_timeout = 5000;

        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            email TEXT NOT NULL UNIQUE COLLATE NOCASE,
            display_name TEXT NOT NULL,
            role TEXT NOT NULL CHECK(role IN ('admin', 'author')),
            hashed_password TEXT NOT NULL,
            salt TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS password_resets (
            token_hash TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            expires_at TEXT NOT NULL,
            used_at TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS blogs (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            slug TEXT NOT NULL,
            content TEXT NOT NULL,
            author_id TEXT NOT NULL,
            author_name TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending' CHECK(status IN ('draft', 'pending', 'approved', 'rejected')),
            rejection_reason TEXT,
            categories_json TEXT NOT NULL DEFAULT '[]',
            tags_json TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL,
            last_updated_at TEXT NOT NULL,
            publish_date TEXT,
            published_at TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_blogs_slug ON blogs(slug);
        CREATE INDEX IF NOT EXISTS idx_blogs_status_pub ON blogs(status, published_at);

        CREATE TABLE IF NOT EXISTS blog_feedback (
            id TEXT PRIMARY KEY,
            blog_id TEXT NOT NULL,
            user_identifier TEXT NOT NULL,
            is_liked INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            UNIQUE(blog_id, user_identifier),
            FOREIGN KEY(blog_id) REFERENCES blogs(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            slug TEXT NOT NULL,
            description TEXT NOT NULL,
            project_link TEXT,
            created_at TEXT NOT NULL,
            last_updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_projects_slug ON projects(slug);

        CREATE TABLE IF NOT EXISTS courses (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            slug TEXT NOT NULL,
            description TEXT NOT NULL,
            detailed_description TEXT NOT NULL,
            price REAL NOT NULL DEFAULT 0,
            discounted_price REAL,
            form_fields_json TEXT NOT NULL DEFAULT '[]',
            recipient_email TEXT,
            registration_button_text TEXT NOT NULL DEFAULT 'Register & Pay',
            is_refundable INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            last_updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_courses_slug ON courses(slug);

        CREATE TABLE IF NOT EXISTS registrations (
            id TEXT PRIMARY KEY,
            course_title TEXT NOT NULL,
            payment_id TEXT NOT NULL UNIQUE,
            payment_link_id TEXT,
            form_data_json TEXT NOT NULL,
            amount_paid REAL NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS temp_registrations (
            id TEXT PRIMARY KEY,
            data_json TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS conversations (
            id TEXT PRIMARY KEY,
            user_name TEXT NOT NULL,
            user_email TEXT NOT NULL,
            subject TEXT,
            messages_json TEXT NOT NULL DEFAULT '[]',
            is_read INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            last_updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS settings (
            id_field TEXT PRIMARY KEY,
            data_json TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS uploads (
            id TEXT PRIMARY KEY,
            filename TEXT NOT NULL,
            storage TEXT NOT NULL,
            url TEXT NOT NULL,
            content_type TEXT,
            size_bytes INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS setup_state (
            id INTEGER PRIMARY KEY CHECK(id = 1),
            token_hash TEXT,
            completed_at TEXT,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS newsletter_subscribers (
            id TEXT PRIMARY KEY,
            email TEXT NOT NULL UNIQUE COLLATE NOCASE,
            name TEXT,
            unsubscribe_token TEXT NOT NULL UNIQUE,
            is_active INTEGER NOT NULL DEFAULT 1,
            subscribed_at TEXT NOT NULL
        );
        ",
    )?;

    // Ensure default settings row exists
    let default_settings = serde_json::json!({
        "displayName": "Your Name",
        "replyEmail": "contact@example.com",
        "smtpHost": "",
        "smtpPort": 465,
        "smtpSecure": true,
        "blogCategories": ["Accessibility", "Web Development", "AI & Automation", "Audio Games", "Tutorials", "News"]
    });
    conn.execute(
        "INSERT OR IGNORE INTO settings (id_field, data_json) VALUES (?1, ?2)",
        params!["admin-config", default_settings.to_string()],
    )?;

    Ok(Arc::new(Mutex::new(conn)))
}
