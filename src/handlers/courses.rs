use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::auth::{current_user, require_admin};
use crate::handlers::{json_err, load_settings, AppState};
use crate::util::{generate_slug, new_id, now_iso, sanitize_html};

fn row_to_course(r: &rusqlite::Row<'_>, include_recipient: bool) -> rusqlite::Result<Value> {
    let form_fields_str: String = r.get(7)?;
    let form_fields: Value = serde_json::from_str(&form_fields_str).unwrap_or_else(|_| json!([]));
    let mut obj = json!({
        "id": r.get::<_, String>(0)?,
        "title": r.get::<_, String>(1)?,
        "slug": r.get::<_, String>(2)?,
        "description": r.get::<_, String>(3)?,
        "detailedDescription": r.get::<_, String>(4)?,
        "price": r.get::<_, f64>(5)?,
        "discountedPrice": r.get::<_, Option<f64>>(6)?,
        "formFields": form_fields,
        "registrationButtonText": r.get::<_, String>(9)?,
        "isRefundable": r.get::<_, i64>(10)? != 0,
        "createdAt": r.get::<_, String>(11)?,
        "lastUpdatedAt": r.get::<_, String>(12)?
    });
    if include_recipient {
        obj["recipientEmail"] = json!(r.get::<_, Option<String>>(8)?);
    }
    Ok(obj)
}

pub async fn list_courses(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let is_admin = current_user(&headers, &state.cfg, &state.db)
        .map(|u| u.role == "admin")
        .unwrap_or(false);
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let mut stmt = match conn.prepare(
        "SELECT id, title, slug, description, detailed_description, price, discounted_price,
                form_fields_json, recipient_email, registration_button_text, is_refundable,
                created_at, last_updated_at
         FROM courses ORDER BY created_at DESC",
    ) {
        Ok(s) => s,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("DB error: {e}")),
    };
    let items: Vec<Value> = stmt
        .query_map([], |r| row_to_course(r, is_admin))
        .map(|it| it.flatten().collect())
        .unwrap_or_default();
    (StatusCode::OK, Json(Value::Array(items))).into_response()
}

pub async fn get_course(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id_or_slug): Path<String>,
) -> Response {
    let is_admin = current_user(&headers, &state.cfg, &state.db)
        .map(|u| u.role == "admin")
        .unwrap_or(false);
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let course = conn
        .query_row(
            "SELECT id, title, slug, description, detailed_description, price, discounted_price,
                    form_fields_json, recipient_email, registration_button_text, is_refundable,
                    created_at, last_updated_at
             FROM courses WHERE id = ?1 OR slug = ?1 LIMIT 1",
            params![id_or_slug],
            |r| row_to_course(r, is_admin),
        )
        .optional()
        .unwrap_or(None);
    match course {
        Some(c) => (StatusCode::OK, Json(c)).into_response(),
        None => json_err(StatusCode::NOT_FOUND, "Course not found."),
    }
}

pub async fn create_course(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(code) = require_admin(&headers, &state.cfg, &state.db) {
        return json_err(code, "Forbidden");
    }
    let title = body.get("title").and_then(|v| v.as_str()).unwrap_or("").trim();
    if title.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Course title is required.");
    }
    let description = body.get("description").and_then(|v| v.as_str()).unwrap_or("").trim();
    let detailed_description = sanitize_html(body.get("detailedDescription").and_then(|v| v.as_str()).unwrap_or(""));
    let price = body.get("price").and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))).unwrap_or(0.0);
    let discounted_price = body.get("discountedPrice").and_then(|v| {
        if v.is_null() { None } else { v.as_f64().or_else(|| v.as_str().and_then(|s| if s.trim().is_empty() { None } else { s.parse().ok() })) }
    });
    let form_fields_json = match body.get("formFields") {
        Some(Value::String(s)) => s.clone(),
        Some(v) => serde_json::to_string(v).unwrap_or_else(|_| "[]".to_string()),
        None => "[]".to_string(),
    };
    let recipient_email = body.get("recipientEmail").and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let btn_text = body.get("registrationButtonText").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()).unwrap_or("Register & Pay");
    let is_refundable: i64 = if body.get("isRefundable").and_then(|v| v.as_bool()).unwrap_or(false) { 1 } else { 0 };

    let id = new_id();
    let slug = generate_slug(title);
    let now = now_iso();

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    if let Err(e) = conn.execute(
        "INSERT INTO courses (id, title, slug, description, detailed_description, price, discounted_price,
                              form_fields_json, recipient_email, registration_button_text, is_refundable,
                              created_at, last_updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
        params![id, title, slug, description, detailed_description, price, discounted_price, form_fields_json, recipient_email, btn_text, is_refundable, now],
    ) {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Failed to add course: {e}"));
    }
    (StatusCode::CREATED, Json(json!({ "message": "Course created.", "id": id, "slug": slug }))).into_response()
}

pub async fn update_course(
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
    let exists: Option<(String, String, String, f64, Option<f64>, String, Option<String>, String, i64)> = conn
        .query_row(
            "SELECT title, description, detailed_description, price, discounted_price,
                    form_fields_json, recipient_email, registration_button_text, is_refundable
             FROM courses WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?)),
        )
        .optional()
        .unwrap_or(None);
    let Some((old_title, old_desc, old_det, old_price, old_disc, old_ff, old_rec, old_btn, old_ref)) = exists else {
        return json_err(StatusCode::NOT_FOUND, "Course not found.");
    };

    let title = body.get("title").and_then(|v| v.as_str()).map(|s| s.trim().to_string()).unwrap_or(old_title);
    let slug = generate_slug(&title);
    let desc = body.get("description").and_then(|v| v.as_str()).map(|s| s.trim().to_string()).unwrap_or(old_desc);
    let det = body.get("detailedDescription").and_then(|v| v.as_str()).map(sanitize_html).unwrap_or(old_det);
    let price = body.get("price").and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))).unwrap_or(old_price);
    let disc = if body.get("discountedPrice").is_some() {
        body.get("discountedPrice").and_then(|v| {
            if v.is_null() { None } else { v.as_f64().or_else(|| v.as_str().and_then(|s| if s.trim().is_empty() { None } else { s.parse().ok() })) }
        })
    } else {
        old_disc
    };
    let ff = if let Some(v) = body.get("formFields") {
        match v {
            Value::String(s) => s.clone(),
            other => serde_json::to_string(other).unwrap_or_else(|_| "[]".to_string()),
        }
    } else {
        old_ff
    };
    let rec = if body.get("recipientEmail").is_some() {
        body.get("recipientEmail").and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    } else {
        old_rec
    };
    let btn = body.get("registrationButtonText").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()).map(|s| s.to_string()).unwrap_or(old_btn);
    let is_ref = body.get("isRefundable").and_then(|v| v.as_bool()).map(|b| if b { 1 } else { 0 }).unwrap_or(old_ref);
    let now = now_iso();

    let _ = conn.execute(
        "UPDATE courses SET title=?1, slug=?2, description=?3, detailed_description=?4, price=?5,
                            discounted_price=?6, form_fields_json=?7, recipient_email=?8,
                            registration_button_text=?9, is_refundable=?10, last_updated_at=?11
         WHERE id=?12",
        params![title, slug, desc, det, price, disc, ff, rec, btn, is_ref, now, id],
    );
    (StatusCode::OK, Json(json!({ "message": "Course updated.", "slug": slug }))).into_response()
}

pub async fn delete_course(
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
    let deleted = conn.execute("DELETE FROM courses WHERE id = ?1", params![id]).unwrap_or(0);
    if deleted == 0 {
        return json_err(StatusCode::NOT_FOUND, "Course not found.");
    }
    (StatusCode::OK, Json(json!({ "message": "Course deleted." }))).into_response()
}

pub async fn temp_store_save(State(state): State<AppState>, Json(body): Json<Value>) -> Response {
    let id = new_id();
    let now = now_iso();
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let _ = conn.execute(
        "INSERT INTO temp_registrations (id, data_json, created_at) VALUES (?1, ?2, ?3)",
        params![id, body.to_string(), now],
    );
    (StatusCode::OK, Json(json!({ "tempId": id }))).into_response()
}

pub async fn temp_store_get(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(id) = q.get("id") else {
        return json_err(StatusCode::BAD_REQUEST, "Missing id.");
    };
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
    };
    let raw: Option<String> = conn
        .query_row("SELECT data_json FROM temp_registrations WHERE id = ?1", params![id], |r| r.get(0))
        .optional()
        .unwrap_or(None);
    match raw.and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        Some(v) => (StatusCode::OK, Json(v)).into_response(),
        None => json_err(StatusCode::NOT_FOUND, "Temporary registration not found."),
    }
}

pub async fn create_payment_link(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Response {
    let amount = body
        .get("amount")
        .and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(0.0);
    if amount < 1.0 {
        return json_err(StatusCode::BAD_REQUEST, "Invalid amount provided for payment.");
    }
    let course_title = body.get("courseTitle").and_then(|v| v.as_str()).unwrap_or("Course");
    let customer = body.get("customerDetails").cloned().unwrap_or_else(|| json!({}));
    let cust_name = customer.get("name").and_then(|v| v.as_str()).unwrap_or("Customer");
    let cust_email = customer.get("email").and_then(|v| v.as_str()).unwrap_or("");
    let cust_phone = customer.get("phone").and_then(|v| v.as_str()).unwrap_or("");
    let callback_url = body.get("callbackUrl").and_then(|v| v.as_str()).unwrap_or(&state.cfg.site_url);

    match state
        .integrations
        .create_razorpay_payment_link(amount, course_title, cust_name, cust_email, cust_phone, callback_url)
        .await
    {
        Ok((short_url, payment_link_id)) => {
            (StatusCode::OK, Json(json!({ "short_url": short_url, "payment_link_id": payment_link_id }))).into_response()
        }
        Err((code, msg)) => json_err(
            StatusCode::from_u16(code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            &msg,
        ),
    }
}

pub async fn submit_registration(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Response {
    let payment_link_id = body.get("payment_link_id").and_then(|v| v.as_str()).unwrap_or("");
    let payment_id = body.get("payment_id").and_then(|v| v.as_str()).unwrap_or("");
    let course_title = body.get("courseTitle").and_then(|v| v.as_str()).unwrap_or("");
    let final_price = body
        .get("finalPrice")
        .and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(0.0);
    let form_data = body.get("formData").cloned().unwrap_or_else(|| json!({}));

    if payment_link_id.is_empty() || payment_id.is_empty() || course_title.is_empty() || final_price <= 0.0 {
        return json_err(StatusCode::BAD_REQUEST, "Missing required registration data.");
    }

    let link = match state.integrations.fetch_razorpay_payment_link(payment_link_id).await {
        Ok(l) => l,
        Err((code, msg)) => {
            return json_err(
                StatusCode::from_u16(code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                &msg,
            );
        }
    };

    if link.get("status").and_then(|v| v.as_str()) != Some("paid") {
        return json_err(StatusCode::PAYMENT_REQUIRED, "Payment link status is not paid.");
    }

    let id = new_id();
    let now = now_iso();
    let already_exists = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Database error."),
        };
        let exists: Option<String> = conn
            .query_row("SELECT id FROM registrations WHERE payment_id = ?1", params![payment_id], |r| r.get(0))
            .optional()
            .unwrap_or(None);
        if exists.is_some() {
            true
        } else {
            let _ = conn.execute(
                "INSERT INTO registrations (id, course_title, payment_id, payment_link_id, form_data_json, amount_paid, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![id, course_title, payment_id, payment_link_id, form_data.to_string(), final_price, now],
            );
            false
        }
    };

    if already_exists {
        return (StatusCode::OK, Json(json!({ "message": "Registration already processed." }))).into_response();
    }

    // Send confirmation email if SMTP is configured
    if let Some(user_email) = form_data.get("email").and_then(|v| v.as_str()) {
        let user_name = form_data.get("fullName").and_then(|v| v.as_str()).unwrap_or("User");
        let settings = load_settings(&state.db);
        let html = format!(
            "<p>Hello {user_name},</p>
             <p>Thank you for registering for the course: <strong>{course_title}</strong>.</p>
             <p>Your payment of <strong>₹{final_price:.2}</strong> was successful.</p>
             <p><strong>Payment ID:</strong> {payment_id}</p>
             <p>We will contact you shortly with access details.</p>"
        );
        let _ = state
            .integrations
            .send_email(
                settings.as_ref(),
                user_email,
                &format!("Course Registration Confirmation: {course_title}"),
                &html,
            )
            .await;
    }

    (StatusCode::OK, Json(json!({ "message": "Registration submitted successfully." }))).into_response()
}
