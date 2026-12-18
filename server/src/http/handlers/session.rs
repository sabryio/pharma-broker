//! Who is signed in.
//!
//! The header used to print a constant name, which is the one thing on a screen that must never be
//! invented: a wrong number gets checked, a wrong name gets believed. So the app asks the server who
//! the session belongs to and prints that, and the only thing it may fall back to is the address the
//! person signed in with - an identity that is true rather than a plausible-looking stand-in.

use laravel::prelude::*;

use crate::models::User;
use crate::services::whatsclaw_status::{self, Liveness};

/// The signed-in user's own name and address, as the session holds them.
pub async fn show(
    user: Authenticated<User>,
    config: laravel::config::Section<crate::config::Whatsclaw>,
) -> Json<serde_json::Value> {
    // Two different facts, and the reply gate needs both. `configured` says a gateway is set up at
    // all; `status` says whether that gateway's session can send right now. Asking only the first is
    // how a dropped session came to offer replies it could not send.
    let whatsclaw_configured = !config.base_url.trim().is_empty() && !config.session_key.trim().is_empty();

    let whatsclaw_status = if whatsclaw_configured {
        match whatsclaw_status::probe(&config.base_url, &config.session_key).await {
            Some(status) => status,
            // Not a status: the gateway did not answer. The screen says that rather than pretending
            // the session is down, because the two need different things from the person reading it.
            None => match Liveness::Unreachable {
                Liveness::Unreachable => "unreachable".to_owned(),
                Liveness::Live => unreachable!(),
                Liveness::NotLive => unreachable!(),
            },
        }
    } else {
        "unconfigured".to_owned()
    };

    Json(serde_json::json!({
        "name": user.name,
        "email": user.email,
        "whatsclaw_configured": whatsclaw_configured,
        "whatsclaw_status": whatsclaw_status,
    }))
}
