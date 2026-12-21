//! What the gateway last said about the session, held rather than re-asked.
//!
//! Two sources answer the same question and neither is enough alone. The webhook says what happened
//! and why, at the moment it happened, and it is gone if nothing stores it - which is what used to
//! happen: `session.disconnected` was classified, logged, answered 202 and forgotten, so a shop whose
//! session dropped mid-morning read "connected" until a page reload happened to fail its probe. A probe
//! says what is true while it runs and nothing about why, and it costs 800 ms on every page.
//!
//! So the stored fact is the record and the probe is the present. Where they disagree the probe wins
//! about the present and the record keeps the reason: a gateway that answers `connected` while the
//! store says `disconnected` means the session came back without an event, which is a fact worth
//! writing down rather than a contradiction to resolve in favour of the older of the two.

use laravel::db::AssertSqlSafe;
use laravel::time::Timestamp;

use crate::models::SessionState;

/// A stored fact, as the rule below reads it. Kept separate from the model row so the rule can be
/// tested without a database, and so the model's own fields can change without moving it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub status: String,
    pub reason: Option<String>,
    pub source: String,
    pub recorded_at: Timestamp,
}

impl From<SessionState> for Held {
    fn from(state: SessionState) -> Self {
        Held {
            status: state.status,
            reason: state.reason,
            source: state.source,
            recorded_at: state.recorded_at,
        }
    }
}

/// What a screen should be told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    /// `connected`, `disconnected`, `unreachable`, `unconfigured`, or whatever the gateway named.
    pub status: String,
    /// Why it dropped, in the gateway's own words, when it said.
    pub reason: Option<String>,
    /// When this became the answer.
    pub recorded_at: Option<Timestamp>,
    /// `event` when the gateway told us, `probe` when asking found it out, `none` when neither did.
    pub source: String,
}

/// Record what the gateway said, replacing what we held for that session.
pub async fn record(session_id: &str, status: &str, reason: Option<&str>, source: &str) -> laravel::Result<()> {
    let at = laravel::now().timestamp();
    let session_id = session_id.to_owned();
    let status = status.to_owned();
    let reason = reason.map(str::to_owned);
    let source = source.to_owned();

    laravel::db::transaction(async |tx| {
        // One row per session, written twice at most per drop: the update carries the same
        // `recorded_at` the insert would, so a later event always wins over an earlier one.
        tx.query(AssertSqlSafe(
            "insert into session_states (session_id, status, reason, source, recorded_at, created_at, updated_at) \
             values (?, ?, ?, ?, ?, ?, ?) \
             on conflict(session_id) do update set status = excluded.status, reason = excluded.reason, \
             source = excluded.source, recorded_at = excluded.recorded_at, updated_at = excluded.updated_at"
                .to_owned(),
        ))
        .bind(session_id.clone())
        .bind(status.clone())
        .bind(reason.clone())
        .bind(source.clone())
        .bind(at)
        .bind(at)
        .bind(at)
        .statement()
        .await?;

        Ok(())
    })
    .await
}

/// The stored fact, if there is one.
pub async fn stored() -> laravel::Result<Option<SessionState>> {
    SessionState::query().order_by(SessionState::id.desc()).first().await
}

/// What the store should be corrected to, if anything.
///
/// A probe that answered something the store does not say is newer evidence, and a record that is
/// contradicted by newer evidence and stays as it is has chosen to be wrong. So it is written, with
/// `source = probe` and the old reason dropped, because a reason for a status that no longer holds
/// explains nothing.
///
/// Four things it deliberately does not do. A probe that failed is not evidence of anything and
/// writes nothing. A probe that agrees writes nothing, so a screen polling every thirty seconds does
/// not turn the record into a log of probes - that is the version of this rule that quietly reverts to
/// what the original ruling was against. Staleness is not a condition: a minute-old fact a probe
/// contradicts is still wrong, and a six-hour-old fact a probe agrees with needs no correction. And
/// with nothing stored there is nothing to correct: a correction needs a row to correct, so an empty
/// store returns `None` here rather than a status the caller could write against a session id it does
/// not have. That refusal belongs in the rule and not only in the caller, because "the caller happens
/// not to do that today" is true until somebody changes the caller.
pub fn correction(stored: Option<&Held>, probed: Option<&str>) -> Option<String> {
    let state = stored?;
    let probed = probed?.trim();

    if probed.is_empty() || state.status == probed {
        return None;
    }

    Some(probed.to_owned())
}

/// The answer for a screen: the probe's present, the store's reason and age.
///
/// `probed` is `None` when the gateway did not answer, which is not the same fact as a session that
/// answered "disconnected" - and the caller passes `None` rather than a made-up string so that
/// difference survives to the screen.
pub fn resolve(stored: Option<Held>, probed: Option<&str>, now: Timestamp) -> Fact {
    match (stored, probed) {
        // The probe is the present. If it disagrees with the store, the store was out of date and the
        // reason it held is kept only while it still describes the same status.
        (Some(state), Some(status)) => {
            let agrees = state.status == status;

            Fact {
                status: status.to_owned(),
                reason: agrees.then(|| state.reason.clone()).flatten(),
                recorded_at: if agrees { Some(state.recorded_at) } else { Some(now) },
                source: if agrees { state.source } else { "probe".to_owned() },
            }
        }

        // The gateway did not answer: the store is all there is, and it says how old it is rather
        // than claiming to be the present.
        (Some(state), None) => Fact {
            status: state.status,
            reason: state.reason,
            recorded_at: Some(state.recorded_at),
            source: state.source,
        },

        // Nothing stored and the gateway did not answer: say so rather than guessing.
        (None, None) => Fact {
            status: "unreachable".to_owned(),
            reason: None,
            recorded_at: None,
            source: "none".to_owned(),
        },

        (None, Some(status)) => Fact {
            status: status.to_owned(),
            reason: None,
            recorded_at: Some(now),
            source: "probe".to_owned(),
        },
    }
}
