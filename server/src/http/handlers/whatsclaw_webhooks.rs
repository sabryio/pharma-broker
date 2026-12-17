use laravel::model::create;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::actions::session_events::{classify_disconnect, DisconnectAction};
use crate::jobs::ParseMessage;
use crate::models::Message;

/// The webhook envelope: one delivery per event (`webhook_service.rs:52-67`).
#[derive(Debug, Deserialize)]
struct Delivery {
    /// The delivery id. Stable across retries and replays of this delivery, not across events.
    id: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    session_id: Option<String>,
    #[serde(default)]
    data: serde_json::Value,
}

/// The stored message inside `data.message`. whatsclaw's field names, with the spellings this
/// consumer accepts where the contract document leaves them implicit.
#[derive(Debug, Deserialize)]
struct Inbound {
    /// whatsclaw's own id: the ingest key (contract §6).
    id: String,
    #[serde(default)]
    provider_message_id: Option<String>,
    #[serde(default, alias = "chat_jid", alias = "chatJid")]
    group_jid: Option<String>,
    #[serde(default)]
    group_name: Option<String>,
    #[serde(default)]
    sender_jid: Option<String>,
    #[serde(default, alias = "sender_phone")]
    sender_number: Option<String>,
    #[serde(default, alias = "push_name")]
    sender_name: Option<String>,
    #[serde(default, alias = "body", alias = "content")]
    text: Option<String>,
    #[serde(default)]
    media: Option<serde_json::Value>,
    #[serde(default)]
    media_refused: Option<serde_json::Value>,
    #[serde(default)]
    created_at: Option<String>,
}

pub async fn store(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let body = request.content().cloned().unwrap_or_default();

    let Ok(delivery) = serde_json::from_slice::<Delivery>(&body) else {
        // A delivery this consumer cannot read is terminal: a retry would send the same bytes.
        laravel::abort!(422);
    };

    match delivery.kind.as_str() {
        "message.received" => ingest(delivery).await,
        "message.status" | "status.received" => {
            // Receipts and posted statuses are not stored yet; answering 2xx keeps them delivered.
            Ok(Json(json!({ "status": "ignored", "delivery": delivery.id })))
        }
        "session.connected" => {
            tracing::info!(
                session_id = delivery.session_id.as_deref().unwrap_or(""),
                "whatsclaw session connected"
            );

            Ok(Json(json!({ "status": "accepted" })))
        }
        "session.disconnected" => {
            let reason = delivery.data.get("reason").and_then(|value| value.as_str());

            match classify_disconnect(reason) {
                DisconnectAction::NeedsHuman => tracing::error!(
                    session_id = delivery.session_id.as_deref().unwrap_or(""),
                    reason = reason.unwrap_or("null"),
                    "whatsclaw session needs a person"
                ),
                DisconnectAction::Retryable => tracing::warn!(
                    session_id = delivery.session_id.as_deref().unwrap_or(""),
                    reason = reason.unwrap_or("null"),
                    "whatsclaw session dropped"
                ),
                DisconnectAction::Requested => tracing::info!(
                    session_id = delivery.session_id.as_deref().unwrap_or(""),
                    "whatsclaw session disconnected on request"
                ),
            }

            Ok(Json(json!({ "status": "accepted" })))
        }
        other => {
            tracing::info!(event = other, "whatsclaw event not handled");

            Ok(Json(json!({ "status": "ignored", "event": other })))
        }
    }
}

async fn ingest(delivery: Delivery) -> laravel::Result<Json<serde_json::Value>> {
    let Ok(message) = serde_json::from_value::<Inbound>(
        delivery.data.get("message").cloned().unwrap_or_default(),
    ) else {
        laravel::abort!(422);
    };

    if Message::query()
        .filter(Message::external_id.eq(&message.id))
        .exists()
        .await?
    {
        return Ok(Json(json!({ "status": "duplicate", "message_id": message.id })));
    }

    let stored = create!(Message {
        external_id: &message.id,
        provider_message_id: message.provider_message_id.clone(),
        group_jid: message
            .group_jid
            .as_deref()
            .unwrap_or("unknown"),
        group_name: message.group_name.clone(),
        sender_jid: message.sender_jid.clone(),
        sender_phone: message.sender_number.clone(),
        sender_name: message.sender_name.clone(),
        content: message.text.as_deref().unwrap_or_default(),
        media: message.media.as_ref().map(serde_json::Value::to_string),
        media_refused: message.media_refused.as_ref().map(serde_json::Value::to_string),
        sent_iso: message.created_at.clone(),
    })
    .await?;

    ParseMessage { message_id: stored.id }.dispatch().await?;

    Ok(Json(json!({ "status": "accepted", "id": stored.id })))
}
