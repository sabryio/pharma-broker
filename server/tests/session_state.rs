//! What the store and the probe add up to, and what happens when they disagree.
//!
//! These are `#[laravel::test]` rather than plain unit tests because the clock is the application's:
//! `laravel::now()` is only meaningful inside it, and a fact with no time cannot say how old it is.

use laravel::Application;

use app::services::session_state::{Held, resolve};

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
