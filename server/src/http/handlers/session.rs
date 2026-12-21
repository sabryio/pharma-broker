//! Who is signed in.
//!
//! The header used to print a constant name, which is the one thing on a screen that must never be
//! invented: a wrong number gets checked, a wrong name gets believed. So the app asks the server who
//! the session belongs to and prints that, and the only thing it may fall back to is the address the
//! person signed in with - an identity that is true rather than a plausible-looking stand-in.

use laravel::prelude::*;

use crate::models::User;
use crate::services::whatsclaw_status;

/// The signed-in user's own name and address, as the session holds them.
pub async fn show(
    user: Authenticated<User>,
    config: laravel::config::Section<crate::config::Whatsclaw>,
) -> Json<serde_json::Value> {
    // Two different facts, and the reply gate needs both. `configured` says a gateway is set up at
    // all; `status` says whether that gateway's session can send right now. Asking only the first is
    // how a dropped session came to offer replies it could not send.
    let whatsclaw_configured = !config.base_url.trim().is_empty() && !config.session_key.trim().is_empty();

    // The probe answers for the present; the stored event answers for what happened and why. Asking
    // the gateway on every page was the only source before, so a session that dropped mid-morning
    // read "connected" until a reload happened to fail - while the event that said so had already
    // arrived and been thrown away.
    let (whatsclaw_status, reason, recorded_at, source) = if whatsclaw_configured {
        let probed = whatsclaw_status::probe(&config.base_url, &config.session_key).await;
        let stored = crate::services::session_state::stored().await.unwrap_or_else(|error| {
            tracing::error!(%error, "the stored session state could not be read");

            None
        });

        let session_id = stored.as_ref().map(|state| state.session_id.clone());
        let held = stored.map(crate::services::session_state::Held::from);

        // Newer evidence corrects the record, and only newer evidence: a probe that failed says
        // nothing, a probe that agrees would only turn the row into a log of probes, and with nothing
        // stored there is no row to correct. The rule refuses all three; matching on the session id as
        // well means no path here can write a row keyed on an id this branch does not have.
        if let (Some(status), Some(session_id)) = (
            crate::services::session_state::correction(held.as_ref(), probed.as_deref()),
            session_id,
        ) && let Err(error) = crate::services::session_state::record(&session_id, &status, None, "probe").await
        {
            tracing::error!(%error, "the session state could not be corrected after a probe");
        }

        let fact = crate::services::session_state::resolve(held, probed.as_deref(), laravel::now().timestamp());

        (
            fact.status,
            fact.reason,
            fact.recorded_at.map(|at| at.to_string()),
            fact.source,
        )
    } else {
        ("unconfigured".to_owned(), None, None, "none".to_owned())
    };

    Json(serde_json::json!({
        "name": user.name,
        "email": user.email,
        "whatsclaw_configured": whatsclaw_configured,
        "whatsclaw_status": whatsclaw_status,
        // Why the session dropped, in the gateway's words, when it said. Absent is a fact too: a
        // gateway that drops without a reason is not a gateway that dropped for no reason.
        "whatsclaw_reason": reason,
        // When the fact was recorded, so a screen can say how old it is rather than implying "now".
        "whatsclaw_since": recorded_at,
        "whatsclaw_source": source,
    }))
}
