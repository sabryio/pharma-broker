//! What the gateway says about the session, reduced to the three facts a screen needs.
//!
//! The reply gate used to ask whether two environment variables were non-empty, which is a statement
//! about configuration and not about a live session. A session that dropped while the config stayed
//! filled in therefore offered replies that could not be sent - worse than the refusal it should have
//! shown, because the refusal names what to do and a dead button names nothing.
//!
//! whatsclaw answers `GET /api/status` with `{session_id, status, phone, connected_at}` (consumer
//! contract §4). This module turns that answer into a fact, and a failed call into a different fact:
//! "the gateway did not answer" and "the gateway says the session is disconnected" are not the same
//! thing and must not read as the same thing on a screen.

use std::time::Duration;

use laravel::http::client;

/// How long the gateway has to answer before the screen stops waiting for it. The header renders on
/// every page, so a gateway that is down must not hold the page: 800 ms is long enough for a local
/// call and short enough that nobody notices the wait.
const PROBE_TIMEOUT: Duration = Duration::from_millis(800);

/// What the gateway's answer means for a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liveness {
    /// `connected`: the session can send.
    Live,
    /// The gateway answered, and the session is not able to send in that state.
    NotLive,
    /// The gateway did not answer, or answered something this build cannot read.
    Unreachable,
}

/// Reduce the gateway's `status` string to a fact.
///
/// Anything the gateway names that is not `connected` is `NotLive` rather than an error: `connecting`,
/// `qr_pending`, `disconnected` and `error` all mean "not now", and a state added later means the same
/// until this build learns it.
pub fn classify(status: Option<&str>) -> Liveness {
    match status {
        Some("connected") => Liveness::Live,
        Some(_) => Liveness::NotLive,
        None => Liveness::Unreachable,
    }
}

/// Ask the gateway. `None` means it did not answer, or answered something unreadable.
pub async fn probe(base_url: &str, session_key: &str) -> Option<String> {
    let url = format!("{}/api/status", base_url.trim_end_matches('/'));

    let response = tokio::time::timeout(
        PROBE_TIMEOUT,
        client::get(url).header("x-api-key", session_key).accept_json(),
    )
    .await
    .ok()?
    .ok()?;

    if !response.successful() {
        return None;
    }

    let body: serde_json::Value = response.json().ok()?;

    body.get("status").and_then(|value| value.as_str()).map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn only_connected_is_live() {
        assert_eq!(classify(Some("connected")), Liveness::Live);
        assert_eq!(classify(Some("disconnected")), Liveness::NotLive);
        assert_eq!(classify(Some("qr_pending")), Liveness::NotLive);
        assert_eq!(classify(Some("connecting")), Liveness::NotLive);
        assert_eq!(classify(Some("error")), Liveness::NotLive);
        // A state this build has never heard of is "not now", not a crash.
        assert_eq!(classify(Some("re_pairing")), Liveness::NotLive);
    }

    #[test]
    fn no_answer_is_not_the_same_fact_as_disconnected() {
        assert_eq!(classify(None), Liveness::Unreachable);
        assert_ne!(classify(None), classify(Some("disconnected")));
    }

    /// A one-shot server that answers with the given status and body, and hands back the request it
    /// saw, so a test can assert the key travelled.
    async fn serve_once(status: u16, body: &'static str) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();

        let handle = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = vec![0u8; 4096];
            let read = stream.read(&mut buffer).await.unwrap();
            let request = String::from_utf8_lossy(&buffer[..read]).to_string();

            let response = format!(
                "HTTP/1.1 {status} OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );

            stream.write_all(response.as_bytes()).await.unwrap();
            stream.flush().await.unwrap();

            request
        });

        (format!("http://{address}"), handle)
    }

    /// Red if the probe stops reading the session's own status field, or stops sending the key - the
    /// gateway would answer 401 and every session would look unreachable.
    #[tokio::test]
    async fn reads_the_status_the_gateway_reports() {
        let (base, seen) = serve_once(
            200,
            r#"{"session_id":"sess_1","status":"disconnected","phone":null,"connected_at":null}"#,
        )
        .await;

        let app = crate::testing::create();

        app.scope(async || {
            let status = probe(&base, "test-key").await;

            assert_eq!(status.as_deref(), Some("disconnected"));
            assert_eq!(classify(status.as_deref()), Liveness::NotLive);
        })
        .await;

        let request = seen.await.unwrap();
        assert!(request.contains("/api/status"), "{request}");
        assert!(request.to_lowercase().contains("x-api-key: test-key"), "{request}");
    }

    #[tokio::test]
    async fn an_unauthorised_answer_is_unreachable_rather_than_a_state() {
        let (base, _seen) = serve_once(401, r#"{"code":"UNAUTHORIZED"}"#).await;

        let app = crate::testing::create();

        app.scope(async || {
            assert_eq!(probe(&base, "wrong-key").await, None);
            assert_eq!(classify(None), Liveness::Unreachable);
        })
        .await;
    }
}
