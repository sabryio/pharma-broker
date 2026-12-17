use laravel::http::client;

/// Why a media fetch did not produce bytes. Kept as a value so the row can say what happened.
#[derive(Debug, PartialEq)]
pub enum MediaError {
    /// Bigger than the cap. Refused rather than truncated: half a picture is worse than none.
    TooLarge { limit: usize },
    /// The gateway has no file for this message: unknown id, another session's message, never had
    /// media, refused media, or bytes swept. All the same 404 (contract §5, `messaging_service.rs:227-246`).
    /// Terminal for this message - never retried.
    NotFound,
    /// The session key was refused, the message has no media, or the route failed.
    Failed(String),
}

/// Fetches the bytes of a message's media with the session key
/// (whatsclaw `apps/backend/docs/consumer-contract.md` §5 and §7.5, `routes.rs:161-162`).
pub async fn fetch(base_url: &str, session_key: &str, message_id: &str, limit: usize) -> Result<Vec<u8>, MediaError> {
    let response = client::get(format!(
        "{}/api/messages/{}/media",
        base_url.trim_end_matches('/'),
        message_id
    ))
    .header("x-api-key", session_key)
    .await
    .map_err(|error| MediaError::Failed(error.to_string()))?;

    if response.status() == 404 {
        return Err(MediaError::NotFound);
    }

    if !response.successful() {
        return Err(MediaError::Failed(format!("media answered {}", response.status())));
    }

    if let Some(length) = response
        .header("content-length")
        .and_then(|value| value.parse::<usize>().ok())
        && length > limit
    {
        return Err(MediaError::TooLarge { limit });
    }

    let bytes = response.bytes().to_vec();

    if bytes.len() > limit {
        return Err(MediaError::TooLarge { limit });
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    /// A one-shot HTTP server that answers every request with the given body.
    async fn serve_once(body: &'static [u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();

        tokio::spawn(async move {
            if let Ok((mut socket, _)) = listener.accept().await {
                let mut buffer = [0_u8; 1024];
                let _ = socket.read(&mut buffer).await;

                let head = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: image/jpeg\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );

                let _ = socket.write_all(head.as_bytes()).await;
                let _ = socket.write_all(body).await;
                let _ = socket.shutdown().await;
            }
        });

        format!("http://{address}")
    }

    /// The HTTP client only works inside the application, so each test runs in its scope.
    #[tokio::test]
    async fn brings_the_bytes_back() {
        let app = crate::testing::create();

        app.scope(async || {
            let base = serve_once(b"fake-jpeg-bytes").await;

            let bytes = fetch(&base, "key", "msg-1", 1024).await.unwrap();

            assert_eq!(bytes, b"fake-jpeg-bytes");
        })
        .await;
    }

    #[tokio::test]
    async fn a_404_is_terminal_rather_than_something_to_retry() {
        let app = crate::testing::create();

        app.scope(async || {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();

            tokio::spawn(async move {
                if let Ok((mut socket, _)) = listener.accept().await {
                    let mut buffer = [0_u8; 1024];
                    let _ = socket.read(&mut buffer).await;
                    let _ = socket
                        .write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                        .await;
                    let _ = socket.shutdown().await;
                }
            });

            let result = fetch(&format!("http://{address}"), "key", "msg-1", 1024).await;

            assert_eq!(result, Err(MediaError::NotFound));
        })
        .await;
    }

    #[tokio::test]
    async fn refuses_rather_than_truncates_when_the_cap_is_passed() {
        let app = crate::testing::create();

        app.scope(async || {
            let base = serve_once(b"far-too-many-bytes-for-the-cap").await;

            let result = fetch(&base, "key", "msg-1", 8).await;

            assert_eq!(result, Err(MediaError::TooLarge { limit: 8 }));
        })
        .await;
    }
}
