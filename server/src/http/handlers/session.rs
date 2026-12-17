//! Who is signed in.
//!
//! The header used to print a constant name, which is the one thing on a screen that must never be
//! invented: a wrong number gets checked, a wrong name gets believed. So the app asks the server who
//! the session belongs to and prints that, and the only thing it may fall back to is the address the
//! person signed in with - an identity that is true rather than a plausible-looking stand-in.

use laravel::prelude::*;

use crate::models::User;

/// The signed-in user's own name and address, as the session holds them.
pub async fn show(
    user: Authenticated<User>,
    config: laravel::config::Section<crate::config::Whatsclaw>,
) -> Json<serde_json::Value> {
    // Whether a WhatsApp session is linked is the server's fact, not the browser's: a reply button
    // enabled because the client guessed is exactly the silent failure the raw list now explains.
    let whatsclaw_configured = !config.base_url.trim().is_empty() && !config.session_key.trim().is_empty();

    Json(serde_json::json!({
        "name": user.name,
        "email": user.email,
        "whatsclaw_configured": whatsclaw_configured,
    }))
}
