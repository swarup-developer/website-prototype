use chrono::Utc;
use lettre::message::{header::ContentType, Mailbox};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use reqwest::Client;
use serde_json::{json, Value};

use crate::config::AppConfig;

#[derive(Clone)]
pub struct Integrations {
    pub http: Client,
    pub cfg: AppConfig,
}

impl Integrations {
    pub fn new(cfg: AppConfig) -> Self {
        let http = Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .build()
            .expect("http client");
        Self { http, cfg }
    }

    /// Resolve effective SMTP config from DB settings overlaid with env credentials
    pub async fn send_email(
        &self,
        settings: Option<&Value>,
        to_email: &str,
        subject: &str,
        html_body: &str,
    ) -> Result<(), String> {
        let smtp_host = self
            .cfg
            .smtp_host
            .clone()
            .or_else(|| {
                settings
                    .and_then(|s| s.get("smtpHost"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .ok_or_else(|| "SMTP host not configured".to_string())?;

        let smtp_port = settings
            .and_then(|s| s.get("smtpPort"))
            .and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
            .map(|p| p as u16)
            .unwrap_or(self.cfg.smtp_port);

        let smtp_secure = settings
            .and_then(|s| s.get("smtpSecure"))
            .and_then(|v| v.as_bool())
            .unwrap_or(self.cfg.smtp_secure);

        let smtp_user = self
            .cfg
            .smtp_user
            .clone()
            .or_else(|| {
                settings
                    .and_then(|s| s.get("smtpUser"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty() && s != "********")
            })
            .ok_or_else(|| "SMTP user not configured".to_string())?;
        let smtp_pass = self
            .cfg
            .smtp_pass
            .clone()
            .or_else(|| {
                settings
                    .and_then(|s| s.get("smtpPass"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty() && s != "********")
            })
            .ok_or_else(|| "SMTP password not configured".to_string())?;

        let display_name = settings
            .and_then(|s| s.get("displayName"))
            .and_then(|v| v.as_str())
            .unwrap_or("Your Name");
        let reply_email = settings
            .and_then(|s| s.get("replyEmail"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&smtp_user);

        let from_addr: Mailbox = format!("{display_name} <{reply_email}>")
            .parse()
            .map_err(|e| format!("Invalid sender address: {e}"))?;
        let to_addr: Mailbox = to_email
            .parse()
            .map_err(|e| format!("Invalid recipient address: {e}"))?;

        let email = Message::builder()
            .from(from_addr)
            .to(to_addr)
            .subject(subject)
            .header(ContentType::TEXT_HTML)
            .body(html_body.to_string())
            .map_err(|e| format!("Failed to build email: {e}"))?;

        let creds = Credentials::new(smtp_user, smtp_pass);
        let builder = if smtp_secure && smtp_port == 465 {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&smtp_host)
                .map_err(|e| format!("SMTP relay error: {e}"))?
                .port(smtp_port)
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&smtp_host)
                .map_err(|e| format!("SMTP starttls error: {e}"))?
                .port(smtp_port)
        };

        let mailer = builder.credentials(creds).build();
        mailer
            .send(email)
            .await
            .map_err(|e| format!("Failed to send email: {e}"))?;
        Ok(())
    }

    pub async fn create_razorpay_payment_link(
        &self,
        amount_inr: f64,
        course_title: &str,
        customer_name: &str,
        customer_email: &str,
        customer_phone: &str,
        callback_url: &str,
    ) -> Result<(String, String), (u16, String)> {
        let key_id = self
            .cfg
            .razorpay_key_id
            .as_deref()
            .ok_or((500, "Payment gateway is not configured (missing RAZORPAY_KEY_ID).".to_string()))?;
        let key_secret = self
            .cfg
            .razorpay_key_secret
            .as_deref()
            .ok_or((500, "Payment gateway is not configured (missing RAZORPAY_KEY_SECRET).".to_string()))?;

        let amount_paise = (amount_inr * 100.0).round() as i64;
        let expire_by = Utc::now().timestamp() + 3600;
        let ref_id = format!("reg_{}", Utc::now().timestamp_millis());

        let payload = json!({
            "amount": amount_paise,
            "currency": "INR",
            "accept_partial": false,
            "expire_by": expire_by,
            "reference_id": ref_id,
            "description": format!("Registration for: {course_title}"),
            "customer": {
                "name": if customer_name.is_empty() { "Customer" } else { customer_name },
                "email": customer_email,
                "contact": customer_phone
            },
            "notify": { "sms": true, "email": true },
            "callback_url": callback_url,
            "callback_method": "get"
        });

        let res = self
            .http
            .post("https://api.razorpay.com/v1/payment_links")
            .basic_auth(key_id, Some(key_secret))
            .json(&payload)
            .send()
            .await
            .map_err(|e| (502, format!("Razorpay request failed: {e}")))?;

        let status = res.status().as_u16();
        let body: Value = res
            .json()
            .await
            .map_err(|e| (502, format!("Invalid Razorpay response: {e}")))?;

        if status >= 400 {
            let msg = body
                .get("error")
                .and_then(|e| e.get("description"))
                .and_then(|d| d.as_str())
                .unwrap_or("Could not create payment link.")
                .to_string();
            return Err((status, msg));
        }

        let short_url = body
            .get("short_url")
            .and_then(|v| v.as_str())
            .ok_or((500, "Razorpay did not return short_url".to_string()))?
            .to_string();
        let id = body
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        Ok((short_url, id))
    }

    pub async fn fetch_razorpay_payment_link(&self, link_id: &str) -> Result<Value, (u16, String)> {
        let key_id = self
            .cfg
            .razorpay_key_id
            .as_deref()
            .ok_or((500, "Payment gateway is not configured.".to_string()))?;
        let key_secret = self
            .cfg
            .razorpay_key_secret
            .as_deref()
            .ok_or((500, "Payment gateway is not configured.".to_string()))?;

        let url = format!("https://api.razorpay.com/v1/payment_links/{link_id}");
        let res = self
            .http
            .get(&url)
            .basic_auth(key_id, Some(key_secret))
            .send()
            .await
            .map_err(|e| (502, format!("Razorpay verify request failed: {e}")))?;

        let status = res.status().as_u16();
        let body: Value = res
            .json()
            .await
            .map_err(|e| (502, format!("Invalid Razorpay response: {e}")))?;

        if status >= 400 {
            let msg = if status == 404 {
                "Payment link not found. Verification failed.".to_string()
            } else {
                body.get("error")
                    .and_then(|e| e.get("description"))
                    .and_then(|d| d.as_str())
                    .unwrap_or("Payment verification failed.")
                    .to_string()
            };
            return Err((status, msg));
        }

        Ok(body)
    }
}
