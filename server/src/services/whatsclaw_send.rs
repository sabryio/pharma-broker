use laravel::http::client;
use serde::{Deserialize, Serialize};

/// Why a send did not produce a message id. Each variant is a code the screen can show.
#[derive(Debug, Clone, PartialEq)]
pub enum SendError {
    /// The key is unknown or revoked (401). Needs a new key, never a retry.
    Unauthorized,
    /// The session is gone (404 NOT_FOUND). Never a retry.
    SessionGone,
    /// The body or the number was refused (400).
    BadRequest(String),
    /// The send limit was hit (429).
    RateLimited,
    /// This build has no transport (503).
    Unavailable,
    /// A transport failure or an answer the contract does not name.
    Failed(String),
}

impl SendError {
    /// The code stored on the row, so the screen can say why rather than show a bare error.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unauthorized => "unauthorized",
            Self::SessionGone => "session_gone",
            Self::BadRequest(_) => "bad_request",
            Self::RateLimited => "rate_limited",
            Self::Unavailable => "unavailable",
            Self::Failed(_) => "failed",
        }
    }
}

/// whatsclaw's answer to a send (`apps/backend/docs/consumer-contract.md` §2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SendReceipt {
    /// whatsclaw's id for the logged message: the value a receipt refers to.
    pub id: String,
    /// WhatsApp's id.
    pub message_id: String,
    pub state: String,
    #[serde(default)]
    pub duplicate: bool,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub timestamp: Option<String>,
}

/// Send one text through the gateway with the session key, which only ever lives on this server.
pub async fn send_text(
    base_url: &str,
    session_key: &str,
    to: &str,
    text: &str,
    idempotency_key: Option<&str>,
) -> Result<SendReceipt, SendError> {
    let mut request = client::post(format!("{}/api/messages/text", base_url.trim_end_matches('/')))
        .header("x-api-key", session_key)
        .accept_json()
        .json(serde_json::json!({ "to": to, "text": text }));

    if let Some(key) = idempotency_key {
        request = request.header("idempotency-key", key);
    }

    let response = request.await.map_err(|error| SendError::Failed(error.to_string()))?;

    match response.status().as_u16() {
        200..=299 => response
            .json::<SendReceipt>()
            .map_err(|error| SendError::Failed(format!("the gateway's answer was not a receipt: {error}"))),
        401 => Err(SendError::Unauthorized),
        404 => Err(SendError::SessionGone),
        429 => Err(SendError::RateLimited),
        503 => Err(SendError::Unavailable),
        status if (400..500).contains(&status) => Err(SendError::BadRequest(format!(
            "the gateway refused the message ({status})"
        ))),
        status => Err(SendError::Failed(format!("the gateway answered {status}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    /// A one-shot server that answers with the given status and body, and hands back the request
    /// it saw so a test can check what we sent.
    async fn serve_once(status: u16, body: &'static str) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();

        let handle = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 4096];
            let read = socket.read(&mut buffer).await.unwrap();
            let request = String::from_utf8_lossy(&buffer[..read]).into_owned();

            let head = format!(
                "HTTP/1.1 {status} OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = socket.write_all(head.as_bytes()).await;
            let _ = socket.write_all(body.as_bytes()).await;
            let _ = socket.shutdown().await;

            request
        });

        (format!("http://{address}"), handle)
    }

    /// Red if the session key stops travelling in `X-Api-Key` (the gateway would answer 401) or if
    /// the receipt stops being read from the answer.
    #[tokio::test]
    async fn sends_with_the_session_key_and_reads_the_receipt() {
        let app = crate::testing::create();

        app.scope(async || {
            let (base, seen) = serve_once(
                200,
                r#"{"id":"wa-1","message_id":"wamid-1","state":"sent","duplicate":false,"to":"201000000000","timestamp":"2026-12-17T12:00:00Z"}"#,
            )
            .await;

            let receipt = send_text(&base, "test-key", "201000000000", "مرحبا", None)
                .await
                .unwrap();

            assert_eq!(receipt.id, "wa-1");
            assert_eq!(receipt.state, "sent");

            let request = seen.await.unwrap();
            assert!(request.to_lowercase().contains("x-api-key: test-key"), "{request}");
            assert!(request.contains("مرحبا"), "{request}");
        })
        .await;
    }

    /// Red if a 429 stops being a rate limit: the screen would show a generic failure and the
    /// operator would retry into the same wall instead of waiting.
    #[tokio::test]
    async fn a_429_is_a_rate_limit_not_a_generic_failure() {
        let app = crate::testing::create();

        app.scope(async || {
            let (base, _seen) = serve_once(429, r#"{"code":"TOO_MANY_REQUESTS"}"#).await;

            let error = send_text(&base, "test-key", "201000000000", "مرحبا", None)
                .await
                .unwrap_err();

            assert_eq!(error, SendError::RateLimited);
            assert_eq!(error.code(), "rate_limited");
        })
        .await;
    }
}
