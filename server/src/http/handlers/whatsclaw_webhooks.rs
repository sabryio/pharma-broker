use laravel::config::Section;
use laravel::model::create;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::config::Whatsclaw;
use crate::jobs::ParseMessage;
use crate::models::Message;

/// One delivery from the gateway. The shape is whatsclaw's to publish; these are the fields the
/// ingest needs, and everything but the id and the text is optional so an extra field, a missing
/// group name or a text-less message never drops a delivery (docs/rewrite/02-whatsclaw-gap.md).
#[derive(Debug, Deserialize)]
struct Delivery {
    #[serde(default)]
    session: Option<String>,
    message: Inbound,
}

#[derive(Debug, Deserialize)]
struct Inbound {
    id: String,
    #[serde(default)]
    group_jid: Option<String>,
    #[serde(default)]
    chat_jid: Option<String>,
    #[serde(default)]
    group_name: Option<String>,
    #[serde(default)]
    sender_jid: Option<String>,
    #[serde(default)]
    sender_phone: Option<String>,
    #[serde(default)]
    sender_name: Option<String>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    timestamp: Option<i64>,
}

pub async fn store(
    whatsclaw: Section<Whatsclaw>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let body = request.content().cloned().unwrap_or_default();

    let Ok(delivery) = serde_json::from_slice::<Delivery>(&body) else {
        laravel::abort!(422);
    };

    let message = delivery.message;

    if Message::query()
        .filter(Message::external_id.eq(&message.id))
        .exists()
        .await?
    {
        return Ok(Json(json!({ "status": "duplicate" })));
    }

    let group_jid = message
        .group_jid
        .or(message.chat_jid)
        .unwrap_or_else(|| "unknown".to_owned());

    let stored = create!(Message {
        external_id: &message.id,
        session_key: delivery
            .session
            .as_deref()
            .unwrap_or(&whatsclaw.session_key),
        group_jid: &group_jid,
        group_name: message.group_name.clone(),
        sender_jid: message.sender_jid.clone(),
        sender_phone: message.sender_phone.clone(),
        sender_name: message.sender_name.clone(),
        content: message.text.as_deref().unwrap_or_default(),
        sent_unix: message.timestamp,
    })
    .await?;

    ParseMessage { message_id: stored.id }.dispatch().await?;

    Ok(Json(json!({ "status": "accepted", "message_id": stored.id })))
}
