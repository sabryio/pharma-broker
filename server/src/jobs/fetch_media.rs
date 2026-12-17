use laravel::config::Section;
use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::config::Whatsclaw;
use crate::models::Message;
use crate::services::whatsclaw_media::{self, MediaError};

#[derive(Queueable)]
pub struct FetchMedia {
    pub message_id: i64,
}

/// The extension decides the Content-Type the browser gets, so it follows the mime the gateway gave.
fn extension_for(mime: Option<&str>) -> &'static str {
    match mime {
        Some("image/jpeg") => "jpg",
        Some("image/png") => "png",
        Some("image/webp") => "webp",
        Some("video/mp4") => "mp4",
        Some("audio/ogg") => "ogg",
        Some("audio/mpeg") => "mp3",
        Some("application/pdf") => "pdf",
        _ => "bin",
    }
}

#[job]
impl FetchMedia {
    async fn handle(self, whatsclaw: Section<Whatsclaw>) -> laravel::Result<()> {
        let mut message = Message::find_or_fail(self.message_id).await?;

        // A message with neither a media descriptor nor a refusal never had media; one with a
        // refusal already says why it is missing, and the route would only answer 404.
        if message.media_mime.is_none() && message.media_size_bytes.is_none() || message.media_refused.is_some() {
            return Ok(());
        }

        match whatsclaw_media::fetch(
            &whatsclaw.base_url,
            &whatsclaw.session_key,
            message.external_id.as_deref().unwrap_or_default(),
            whatsclaw.media_max_bytes,
        )
        .await
        {
            Ok(bytes) => {
                let extension = extension_for(message.media_mime.as_deref());
                let path = format!(
                    "{}/{}.{extension}",
                    whatsclaw.media_dir.trim_end_matches('/'),
                    message.id
                );

                if let Some(parent) = std::path::Path::new(&path).parent() {
                    tokio::fs::create_dir_all(parent).await?;
                }

                tokio::fs::write(&path, &bytes).await?;

                update!(message {
                    media_path: &path,
                    media_bytes: bytes.len() as i64,
                    media_error: None::<String>,
                })
                .await?;
            }
            Err(MediaError::TooLarge { limit }) => {
                update!(message {
                    media_error: format!("media is larger than {limit} bytes")
                })
                .await?;
            }
            Err(MediaError::NotFound) => {
                // Terminal by contract: the gateway has no file and will not grow one.
                update!(message {
                    media_error: "the gateway has no file for this message (404)"
                })
                .await?;
            }
            Err(MediaError::Failed(error)) => {
                update!(message { media_error: error }).await?;
            }
        }

        Ok(())
    }
}
