//! What the store and the probe add up to, and what happens when they disagree.
//!
//! These are `#[laravel::test]` rather than plain unit tests because the clock is the application's:
//! `laravel::now()` is only meaningful inside it, and a fact with no time cannot say how old it is.

use laravel::Application;

use app::services::session_state::{Held, correction, resolve};

fn held(status: &str, reason: Option<&str>, source: &str) -> Held {
    Held {
        status: status.to_owned(),
        reason: reason.map(str::to_owned),
        source: source.to_owned(),
        recorded_at: laravel::now().timestamp(),
    }
}

/// A gateway that does not answer leaves the stored fact saying what happened and why.
///
/// Red before this: there was nothing stored at all, so a dropped session read "unreachable" the
/// moment the gateway stopped answering, and read "connected" until then - the reason the gateway
/// had already sent was in a log line.
#[laravel::test]
async fn _a_gateway_that_does_not_answer_still_leaves_the_stored_fact_saying_why(_app: Application) {
    let fact = resolve(
        Some(held("disconnected", Some("logged_out"), "event")),
        None,
        laravel::now().timestamp(),
    );

    assert_eq!(fact.status, "disconnected");
    assert_eq!(fact.reason.as_deref(), Some("logged_out"));
    assert_eq!(fact.source, "event");
    assert!(fact.recorded_at.is_some(), "a fact with no time cannot be shown as old");
}

/// The interesting case: the session came back without an event.
///
/// The probe is the present, so it wins about the present - and the reason the store held is dropped
/// rather than shown against a status it no longer explains.
#[laravel::test]
async fn a_probe_that_says_connected_beats_a_stored_disconnect(_app: Application) {
    let fact = resolve(
        Some(held("disconnected", Some("logged_out"), "event")),
        Some("connected"),
        laravel::now().timestamp(),
    );

    assert_eq!(fact.status, "connected");
    assert_eq!(fact.reason, None);
    assert_eq!(fact.source, "probe");
}

#[laravel::test]
async fn a_probe_that_agrees_keeps_the_gateways_own_reason(_app: Application) {
    let fact = resolve(
        Some(held("disconnected", Some("logged_out"), "event")),
        Some("disconnected"),
        laravel::now().timestamp(),
    );

    assert_eq!(fact.status, "disconnected");
    assert_eq!(fact.reason.as_deref(), Some("logged_out"));
    assert_eq!(fact.source, "event");
}

#[laravel::test]
async fn nothing_stored_and_no_answer_is_said_rather_than_guessed(_app: Application) {
    let fact = resolve(None, None, laravel::now().timestamp());

    assert_eq!(fact.status, "unreachable");
    assert_eq!(fact.reason, None);
    assert_eq!(fact.source, "none");
    assert_eq!(fact.recorded_at, None);
}

#[laravel::test]
async fn a_probe_with_nothing_stored_is_the_answer_on_its_own(_app: Application) {
    let fact = resolve(None, Some("qr_pending"), laravel::now().timestamp());

    assert_eq!(fact.status, "qr_pending");
    assert_eq!(fact.source, "probe");
}

/// Newer evidence corrects the record; nothing else does.
///
/// The original ruling was "a probe does not write", and it was right about a probe recording itself
/// on every call - that makes `source` meaningless and turns a disagreement into a silent overwrite.
/// It was too broad: a record contradicted by a newer answer and left alone has chosen to be wrong.
/// What decides is whether the probe *answered something else*, not how old the record is.
#[laravel::test]
async fn a_probe_that_answers_something_else_corrects_the_record(_app: Application) {
    assert_eq!(
        correction(
            Some(&held("disconnected", Some("logged_out"), "event")),
            Some("connected")
        ),
        Some("connected".to_owned())
    );
}

/// A probe that agrees writes nothing, so a screen polling every thirty seconds does not turn the row
/// into a log of probes. This is the case that catches the version of the amendment that quietly
/// reverts to writing on every call.
#[laravel::test]
async fn a_probe_that_agrees_writes_nothing(_app: Application) {
    assert_eq!(
        correction(Some(&held("connected", None, "event")), Some("connected")),
        None
    );
}

/// A probe that failed is not evidence of anything.
#[laravel::test]
async fn a_probe_that_failed_writes_nothing(_app: Application) {
    assert_eq!(correction(Some(&held("connected", None, "event")), None), None);
    assert_eq!(correction(Some(&held("connected", None, "event")), Some("  ")), None);
}

/// With nothing stored there is no row to correct, and nothing invents one.
///
/// This case was written the other way round first, asserting the status came back so the caller could
/// record it, and that was the hole the rule was supposed to close: the caller has no session id in
/// that branch, so the row it would have written is keyed on the empty string - a fact that no event
/// can ever match and no screen can ever find. The rule refuses instead. The caller keeps its own
/// narrow shape, and the guarantee does not depend on the caller keeping it.
#[laravel::test]
async fn nothing_stored_is_refused_rather_than_created(_app: Application) {
    assert_eq!(correction(None, Some("connected")), None);
    assert_eq!(correction(None, Some("disconnected")), None);
}
