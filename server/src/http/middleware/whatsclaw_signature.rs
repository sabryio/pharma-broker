use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::config::Whatsclaw;

/// Verifies the HMAC the gateway sends with every webhook before the payload is trusted.
///
/// The exact scheme is whatsclaw's to define; this is the shape the ingest was built against
/// while its contract is unread (docs/rewrite/02-whatsclaw-gap.md): `x-whatsclaw-signature`
/// carries `sha256=<hex>` of the raw request body keyed with `WHATSCLAW_WEBHOOK_SECRET`.
#[middleware]
pub async fn verify_whatsclaw_signature(
    whatsclaw: Section<Whatsclaw>,
    mut request: Request,
    next: Next,
) -> laravel::Result<Response> {
    request.load_input().await?;

    let Some(signature) = request.header("x-whatsclaw-signature").map(str::to_owned) else {
        laravel::abort!(401);
    };

    let payload = request.content().cloned().unwrap_or_default();

    if !signature_matches(&whatsclaw.webhook_secret, &payload, &signature) {
        laravel::abort!(401);
    }

    Ok(next.run(request).await)
}

fn signature_matches(secret: &str, payload: &[u8], header: &str) -> bool {
    let Some(provided) = header.strip_prefix("sha256=").and_then(|hex| hex::decode(hex).ok()) else {
        return false;
    };

    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };

    mac.update(payload);
    mac.verify_slice(&provided).is_ok()
}
