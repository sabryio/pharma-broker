use laravel::http::File;
use laravel::prelude::*;

use crate::models::Message;

/// Serves a message's stored media to a signed-in user. The whatsclaw session key never leaves the
/// server: the browser only ever sees this route, which reads bytes this application already holds.
///
/// One tenant today, so the check is the session plus the record; when branches or roles arrive the
/// policy that says who may see which message belongs here, before the file is touched.
pub async fn show(message: Message) -> laravel::Result<File> {
    let Some(path) = message.media_path else {
        laravel::abort!(404);
    };

    Ok(File::new(path))
}
