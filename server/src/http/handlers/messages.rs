use laravel::prelude::*;

use crate::models::Message;

pub async fn index() -> laravel::Result<Json<Vec<Message>>> {
    let messages = Message::query()
        .order_by(Message::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(messages))
}
