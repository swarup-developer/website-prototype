use axum::{extract::Query, Json};
use chrono::{Datelike, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};

const TIPS: &[&str] = &[
    "Press Tab to move to the next control and Shift+Tab to go back. Try completing a form without touching the mouse.",
    "In NVDA browse mode, press H to jump to the next heading or Shift+H to go back.",
    "Give links descriptive names. Try reading each link on its own to check whether its destination is clear.",
    "Zoom a page to 200% and check that you can still read the text and reach every button.",
    "When a form has an error, name the field and tell the reader how to correct it.",
    "Use a native button for an action and a link for navigation. Both come with built-in keyboard behavior.",
    "In an audio game, let players adjust music and effects separately so they can hear important cues.",
    "Give each page a distinct title so readers can find it quickly among open tabs.",
    "Use empty alt text for decorative images so screen readers can skip them.",
    "When a dialog closes, return focus to the control that opened it.",
    "Use a visible label for every input. Placeholder text disappears as soon as someone starts typing.",
    "Pair color with text when showing a status so readers can tell what changed without relying on color.",
    "Press Ctrl+L in a desktop browser to select the address bar and type a new address.",
];

#[derive(Deserialize)]
pub struct TipQuery {
    date: Option<NaiveDate>,
}

pub async fn daily(Query(query): Query<TipQuery>) -> Json<Value> {
    let date = query.date.unwrap_or_else(|| Utc::now().date_naive());
    let index = date.num_days_from_ce()
        .rem_euclid(TIPS.len() as i32) as usize;
    Json(json!({ "date": date, "tip": TIPS[index] }))
}
