use chrono::Utc;
use uuid::Uuid;

pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn generate_slug(title: &str) -> String {
    let mut out = String::with_capacity(title.len());
    let mut prev_dash = false;
    for c in title.trim().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            prev_dash = false;
        } else if (c.is_whitespace() || c == '-' || c == '_') && !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        format!("post-{}", &new_id()[..8])
    } else {
        out
    }
}

pub fn sanitize_html(raw: &str) -> String {
    ammonia::clean(raw)
}

pub fn strip_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for c in raw.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

pub fn calculate_read_stats(content: &str) -> (usize, usize) {
    let text = strip_html(content);
    let word_count = text.split_whitespace().count();
    let reading_time = ((word_count as f64) / 200.0).ceil().max(1.0) as usize;
    (word_count, reading_time)
}

pub fn sanitize_short_string(input: &str, max_len: usize) -> String {
    input.trim().chars().take(max_len).collect()
}

pub fn is_valid_email(email: &str) -> bool {
    let e = email.trim();
    e.len() >= 5 && e.len() <= 200 && e.contains('@') && e.contains('.') && !e.contains(' ')
}

pub fn is_allowed_upload_ext(filename: &str) -> bool {
    let lower = filename.to_lowercase();
    const ALLOWED: &[&str] = &[
        ".zip", ".pdf", ".txt", ".doc", ".docx", ".xls", ".xlsx", ".ppt", ".pptx",
        ".jpg", ".jpeg", ".png", ".gif", ".webp", ".mp3", ".mp4", ".sh", ".json",
        ".csv", ".md", ".svg",
    ];
    ALLOWED.iter().any(|ext| lower.ends_with(ext))
}

pub fn safe_filename(original: &str) -> String {
    let base = original
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("file");
    let cleaned: String = base
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    if cleaned.is_empty() || cleaned.starts_with('.') {
        format!("file_{}", &new_id()[..8])
    } else {
        cleaned
    }
}
