use std::env;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub port: u16,
    pub bind_addr: String,
    pub db_path: PathBuf,
    pub static_dir: PathBuf,
    pub upload_dir: PathBuf,
    pub allowed_origin: String,
    pub site_url: String,
    pub session_secret: String,
    pub cookie_secure: bool,
    pub razorpay_key_id: Option<String>,
    pub razorpay_key_secret: Option<String>,
    pub smtp_host: Option<String>,
    pub smtp_port: u16,
    pub smtp_user: Option<String>,
    pub smtp_pass: Option<String>,
    pub smtp_secure: bool,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
}

fn opt_env(key: &str) -> Option<String> {
    env::var(key).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

impl AppConfig {
    pub fn from_env() -> Self {
        let port: u16 = opt_env("PORT").and_then(|v| v.parse().ok()).unwrap_or(8096);
        let bind_addr = opt_env("BIND_ADDR").unwrap_or_else(|| "127.0.0.1".to_string());
        let db_path = PathBuf::from(opt_env("DB_PATH").unwrap_or_else(|| "./data/site.db".to_string()));
        let static_dir = PathBuf::from(opt_env("STATIC_DIR").unwrap_or_else(|| "./frontend/build".to_string()));
        let upload_dir = PathBuf::from(opt_env("UPLOAD_DIR").unwrap_or_else(|| "./data/uploads".to_string()));
        let site_url = opt_env("SITE_URL").unwrap_or_else(|| "https://example.com".to_string());
        let allowed_origin = opt_env("ALLOWED_ORIGIN").unwrap_or_else(|| site_url.clone());
        let cookie_secure = opt_env("COOKIE_SECURE")
            .map(|v| v != "false" && v != "0")
            .unwrap_or(site_url.starts_with("https://"));

        let session_secret = opt_env("SESSION_SECRET").unwrap_or_else(|| {
            // Generate an ephemeral secret only if none configured; production sets SESSION_SECRET in env file
            eprintln!("WARNING: SESSION_SECRET not set; using ephemeral secret (sessions reset on restart)");
            uuid::Uuid::new_v4().to_string() + &uuid::Uuid::new_v4().to_string()
        });

        Self {
            port,
            bind_addr,
            db_path,
            static_dir,
            upload_dir,
            allowed_origin,
            site_url,
            session_secret,
            cookie_secure,
            razorpay_key_id: opt_env("RAZORPAY_KEY_ID"),
            razorpay_key_secret: opt_env("RAZORPAY_KEY_SECRET"),
            smtp_host: opt_env("SMTP_HOST"),
            smtp_port: opt_env("SMTP_PORT").and_then(|v| v.parse().ok()).unwrap_or(465),
            smtp_user: opt_env("SMTP_USER"),
            smtp_pass: opt_env("SMTP_PASS"),
            smtp_secure: opt_env("SMTP_SECURE")
                .map(|v| v != "false" && v != "0")
                .unwrap_or(true),
            google_client_id: opt_env("GOOGLE_CLIENT_ID"),
            google_client_secret: opt_env("GOOGLE_CLIENT_SECRET"),
        }
    }

    pub fn google_configured(&self) -> bool {
        self.google_client_id.is_some() && self.google_client_secret.is_some()
    }
}
