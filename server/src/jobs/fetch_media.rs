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

#[job]
impl FetchMedia {
    async fn handle(self, whatsclaw: Section<Whatsclaw>) -> laravel::Result<()> {
        let mut message = Message::find_or_fail(self.message_id).await?;

        if message.media_mime.is_none() && message.media_size_bytes.is_none() {
            return Ok(());
        }

        match whatsclaw_media::fetch(
            &whatsclaw.base_url,
            &whatsclaw.session_key,
            &message.external_id,
            whatsclaw.media_max_bytes,
        )
        .await
        {
            Ok(bytes) => {
                let path = format!("{}/{}.bin", whatsclaw.media_dir.trim_end_matches('/'), message.id);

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
                update!(message { media_error: format!("media is larger than {limit} bytes") }).await?;
            }
            Err(MediaError::Failed(error)) => {
                update!(message { media_error: error }).await?;
            }
        }

        Ok(())
    }
}
