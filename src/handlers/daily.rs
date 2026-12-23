use axum::extract::Query;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{Datelike, FixedOffset, NaiveDate, Timelike, Utc};
use rand::Rng;
use serde_json::json;
use std::collections::HashMap;

const TIPS: &[(&str, &str)] = &[
    ("Linux", "Use `Ctrl + R` in your terminal to reverse-search your command history instantly."),
    ("Accessibility", "Always pair every `<input>` with a clear `<label for=\"...\">` so screen readers announce it properly."),
    ("Productivity", "Break big coding problems into tiny 15-minute steps—shipping small beats stalling on perfection."),
    ("Security", "Never commit `.env` files, private SSH keys, or API secrets to Git. Always keep them in `.gitignore`."),
    ("Rust", "Prefer borrowing (`&str`, `&[T]`) over cloning in hot loops to keep memory usage tiny."),
    ("Web Dev", "Semantic HTML (`<header>`, `<nav>`, `<main>`, `<article>`, `<footer>`) improves both accessibility and SEO for free."),
    ("Linux", "Before running any `sudo` command from the internet, read what it does first—especially pipes to `sh`."),
    ("Accessibility", "Include a `Skip to Main Content` link as the very first focusable element on every page."),
    ("Git", "Run `git status` and `git diff` before every commit so you never accidentally push unwanted changes."),
    ("Performance", "SQLite in WAL mode handles concurrent reads smoothly with almost zero RAM overhead."),
    ("Accessibility", "Use `:focus-visible` instead of removing focus outlines so keyboard users always know where they are."),
    ("Linux", "Keep your Linux Mint system healthy by taking a Timeshift snapshot before major system updates."),
    ("Web Dev", "Keep HTTP-only and Secure flags enabled on session cookies to protect users from XSS cookie theft."),
    ("Productivity", "Write down the exact error message before debugging—reading it carefully solves half the bugs immediately."),
    ("Security", "Always hash passwords with a unique random salt and a slow key-derivation function like PBKDF2 or Argon2."),
    ("Linux", "Use `df -h` to check disk space and `free -h` to check RAM usage on your server in one second."),
    ("Accessibility", "Check color contrast ratios (at least 4.5:1 for normal text) so content stays readable in bright light."),
    ("Rust", "Avoid holding a `std::sync::Mutex` lock across nested helper calls or `.await` points to prevent deadlocks."),
    ("Web Dev", "Provide an RSS feed (`/api/rss.xml`) and XML sitemap (`/api/sitemap.xml`) so readers and search engines discover new posts."),
    ("Backup", "A backup isn't real until you've tested restoring from it at least once—download your Backup ZIP regularly!"),
    ("Linux", "Use SSH keys (`id_ed25519`) instead of passwords for safer, faster server logins."),
    ("Accessibility", "Test every new feature using only the `Tab`, `Shift+Tab`, `Enter`, and `Escape` keys."),
    ("Git", "Write short, clear commit messages describing *why* the change was made, not just which file changed."),
    ("Web Dev", "Sanitize all user-supplied HTML on the server before saving or rendering it to prevent XSS attacks."),
    ("Productivity", "Automate repetitive builds and deployments with GitHub Actions so every push stays consistent."),
];

fn ist_now() -> chrono::DateTime<FixedOffset> {
    let ist = FixedOffset::east_opt(5 * 3600 + 30 * 60).expect("valid IST offset");
    Utc::now().with_timezone(&ist)
}

fn upcoming_festival(today: NaiveDate) -> (&'static str, &'static str, i64, &'static str) {
    let year = today.year();
    let festivals: &[(u32, u32, &str, &str, &str)] = &[
        (1, 1, "New Year", "🎉", "Wishing you a joyful, healthy, and successful New Year!"),
        (1, 14, "Makar Sankranti / Pongal", "🪁", "May the harvest season bring warmth, joy, and prosperity!"),
        (1, 26, "Republic Day", "🇮🇳", "Celebrating India's Constitution, unity, and progress!"),
        (3, 14, "Holi", "🎨", "Wishing you a bright and colorful Holi!"),
        (8, 15, "Independence Day", "🇮🇳", "Happy Independence Day! Proud of our freedom and innovation."),
        (10, 2, "Gandhi Jayanti", "🕊️", "Remembering Mahatma Gandhi's timeless values of peace and truth."),
        (10, 20, "Dussehra", "✨", "May good always triumph over evil—wishing you a happy Dussehra!"),
        (11, 8, "Diwali", "🪔", "May the festival of lights illuminate your life with happiness!"),
        (12, 25, "Christmas", "🎄", "Wishing you peace, love, and joy this Christmas!"),
    ];

    let mut best: Option<(&'static str, &'static str, i64, &'static str)> = None;
    for y in [year, year + 1] {
        for &(month, day, name, emoji, message) in festivals {
            if let Some(date) = NaiveDate::from_ymd_opt(y, month, day) {
                let days = (date - today).num_days();
                if days >= 0 {
                    if best.map(|b| days < b.2).unwrap_or(true) {
                        best = Some((name, emoji, days, message));
                    }
                }
            }
        }
    }
    best.unwrap_or(("New Year", "🎉", 1, "Wishing you a wonderful year ahead!"))
}

pub async fn tip_of_the_day(Query(q): Query<HashMap<String, String>>) -> Response {
    let now = ist_now();
    let idx = if q.get("random").map(|v| v == "1" || v == "true").unwrap_or(false) {
        rand::thread_rng().gen_range(0..TIPS.len())
    } else {
        (now.ordinal() as usize + now.year() as usize) % TIPS.len()
    };
    let (category, tip) = TIPS[idx];
    (
        StatusCode::OK,
        Json(json!({
            "date": now.format("%Y-%m-%d").to_string(),
            "category": category,
            "tip": tip,
            "index": idx + 1,
            "total": TIPS.len()
        })),
    )
        .into_response()
}

pub async fn greeting() -> Response {
    let now = ist_now();
    let hour = now.hour();
    let (greeting_text, greeting_emoji) = match hour {
        5..=11 => ("Good Morning", "🌅"),
        12..=16 => ("Good Afternoon", "☀️"),
        17..=20 => ("Good Evening", "🌆"),
        _ => ("Good Night", "🌙"),
    };

    let today = now.date_naive();
    let (fest_name, fest_emoji, days_away, fest_msg) = upcoming_festival(today);
    let fest_display_name = if fest_name == "New Year" && days_away > 0 {
        format!("New Year {}", today.year() + 1)
    } else if fest_name == "New Year" {
        format!("New Year {}", today.year())
    } else {
        fest_name.to_string()
    };

    let festival_banner = if days_away == 0 {
        format!("{fest_emoji} Happy {fest_display_name}! {fest_msg}")
    } else if days_away == 1 {
        format!("{fest_emoji} {fest_display_name} is tomorrow! {fest_msg}")
    } else {
        format!("{fest_emoji} {fest_display_name} is coming in {days_away} days!")
    };

    (
        StatusCode::OK,
        Json(json!({
            "greeting": greeting_text,
            "emoji": greeting_emoji,
            "year": now.year(),
            "date": now.format("%B %-d, %Y").to_string(),
            "festival": {
                "name": fest_display_name,
                "emoji": fest_emoji,
                "daysAway": days_away,
                "message": fest_msg,
                "banner": festival_banner
            }
        })),
    )
        .into_response()
}
