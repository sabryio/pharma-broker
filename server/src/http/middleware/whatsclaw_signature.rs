use hmac::{Hmac, Mac};
use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use sha2::Sha256;

use crate::config::Whatsclaw;

/// Verifies a webhook delivery the way whatsclaw signs it: `X-Whatsclaw-Signature: v1=<hex>` is an
/// HMAC-SHA256 of `"<X-Whatsclaw-Timestamp>.<raw body>"` keyed with the session's webhook secret.
/// (whatsclaw `apps/backend/crates/application/src/services/webhook_service.rs:342-350`, `:38`.)
#[middleware]
pub async fn verify_whatsclaw_signature(
    whatsclaw: Section<Whatsclaw>,
    mut request: Request,
    next: Next,
) -> laravel::Result<Response> {
    request.load_input().await?;

    let Some(timestamp) = request.header("x-whatsclaw-timestamp").map(str::to_owned) else {
        laravel::abort!(401);
    };

    let Some(signature) = request.header("x-whatsclaw-signature").map(str::to_owned) else {
        laravel::abort!(401);
    };

    let payload = request.content().cloned().unwrap_or_default();

    if !signature_matches(&whatsclaw.webhook_secret, &timestamp, &payload, &signature) {
        laravel::abort!(401);
    }

    Ok(next.run(request).await)
}

fn signature_matches(secret: &str, timestamp: &str, payload: &[u8], header: &str) -> bool {
    let Some(provided) = header.strip_prefix("v1=").and_then(|hex| hex::decode(hex).ok()) else {
        return false;
    };

    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };

    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(payload);

    mac.verify_slice(&provided).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign(secret: &str, timestamp: &str, body: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(format!("{timestamp}.{body}").as_bytes());

        format!("v1={}", hex::encode(mac.finalize().into_bytes()))
    }

    #[test]
    fn accepts_the_signature_whatsclaw_sends() {
        let body = r#"{"id":"d-1","type":"message.received"}"#;
        let header = sign("secret", "1765000000", body);

        assert!(signature_matches("secret", "1765000000", body.as_bytes(), &header));
    }

    #[test]
    fn rejects_a_signature_over_a_different_timestamp() {
        let body = r#"{"id":"d-1"}"#;
        let header = sign("secret", "1765000000", body);

        assert!(!signature_matches("secret", "1765000001", body.as_bytes(), &header));
    }

    #[test]
    fn rejects_a_signature_without_the_v1_prefix_or_from_another_secret() {
        let body = "{}";

        assert!(!signature_matches(
            "secret",
            "1",
            body.as_bytes(),
            &sign("secret", "1", body).replace("v1=", "")
        ));
        assert!(!signature_matches(
            "other",
            "1",
            body.as_bytes(),
            &sign("secret", "1", body)
        ));
    }
}
