//! Resend REST transport. Render free web services block outbound SMTP
//! ports (25/465/587) and cut TLS handshakes to resend.com on alternate
//! ports, so production mail goes over HTTPS instead (docs/email.md).

use loco_rs::{mailer::Email, Error, Result};

const RESEND_API: &str = "https://api.resend.com/emails";
/// Resend's shared sender - the only `from` allowed before a domain is
/// verified; it delivers to the account owner's email address.
const DEFAULT_FROM: &str = "onboarding@resend.dev";

pub async fn send(api_key: &str, email: &Email) -> Result<()> {
    let from = email
        .from
        .clone()
        .or_else(|| std::env::var("MAILER_FROM").ok())
        .unwrap_or_else(|| DEFAULT_FROM.to_string());
    let payload = serde_json::json!({
        "from": from,
        "to": [email.to],
        "subject": email.subject,
        "text": email.text,
        "html": email.html,
    });
    let key = api_key.to_string();
    let result = tokio::task::spawn_blocking(move || {
        ureq::post(RESEND_API)
            .header("Authorization", format!("Bearer {key}"))
            .send_json(&payload)
    })
    .await
    .map_err(|e| Error::string(&format!("resend send task failed: {e}")))?;

    match result {
        Ok(_) => Ok(()),
        Err(ureq::Error::StatusCode(code)) => Err(Error::string(&format!(
            "resend API rejected send: HTTP {code}"
        ))),
        Err(e) => Err(Error::string(&format!("resend API request failed: {e}"))),
    }
}
