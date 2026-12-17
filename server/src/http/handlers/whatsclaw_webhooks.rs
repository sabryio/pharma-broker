use laravel::model::create;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::actions::session_events::{DisconnectAction, classify_disconnect};
use crate::jobs::{FetchMedia, ParseMessage};
use crate::models::{Chat, Message, Participant};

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

/// `data.message`, key by key per contract §5.1 (`message_log.rs:447-497`). Keys without
/// `skip_serializing_if` are always present and null when empty; keys with it are omitted entirely,
/// so an absent `sender_jid` or `group_name` is normal.
#[derive(Debug, Deserialize)]
struct Inbound {
    id: String,
    provider_message_id: String,
    direction: String,
    peer: String,
    chat: String,
    #[serde(default)]
    sender: Option<String>,
    #[serde(default)]
    sender_number: Option<String>,
    #[serde(default)]
    sender_jid: Option<String>,
    #[serde(default)]
    group_name: Option<String>,
    kind: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    media: Option<Media>,
    #[serde(default)]
    media_refused: Option<String>,
    created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Media {
    #[serde(default)]
    mime: Option<String>,
    #[serde(default)]
    size_bytes: Option<i64>,
    #[serde(default)]
    file_name: Option<String>,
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

/// The participant row for a JID, created the first time that person writes. A later message fills
/// in a name or a number that an earlier one did not carry.
async fn participant_for(jid: &str, number: Option<&str>, name: Option<&str>) -> laravel::Result<i64> {
    if let Some(existing) = Participant::query().filter(Participant::jid.eq(jid)).first().await? {
        return Ok(existing.id);
    }

    let created = create!(Participant {
        jid,
        number: number.map(str::to_owned),
        name: name.map(str::to_owned),
    })
    .await?;

    Ok(created.id)
}

/// The chat row for a JID. `group` is decided by the JID's shape, not by whether a name arrived:
/// a group whose name the gateway did not know is still a group.
async fn chat_for(jid: &str, name: Option<&str>, group: bool) -> laravel::Result<i64> {
    if let Some(existing) = Chat::query().filter(Chat::jid.eq(jid)).first().await? {
        return Ok(existing.id);
    }

    let created = create!(Chat {
        jid,
        kind: if group { "group" } else { "direct" },
        name: name.map(str::to_owned),
    })
    .await?;

    Ok(created.id)
}

async fn ingest(delivery: Delivery) -> laravel::Result<Json<serde_json::Value>> {
    let Ok(message) = serde_json::from_value::<Inbound>(delivery.data.get("message").cloned().unwrap_or_default())
    else {
        laravel::abort!(422);
    };

    if Message::query()
        .filter(Message::external_id.eq(&message.id))
        .exists()
        .await?
    {
        return Ok(Json(json!({ "status": "duplicate", "message_id": message.id })));
    }

    // The writer and the conversation as rows, so a page names them once instead of parsing the
    // wire strings. The same person in two groups is one participant and two chats: the identity is
    // the JID, and which group a message came from is the message's chat, not the participant's.
    let participant_id = match message.sender_jid.as_deref() {
        Some(jid) => Some(participant_for(jid, message.sender_number.as_deref(), message.sender.as_deref()).await?),
        None => None,
    };

    let chat_id = Some(
        chat_for(
            &message.chat,
            message.group_name.as_deref(),
            message.chat.ends_with("@g.us"),
        )
        .await?,
    );

    let stored = create!(Message {
        external_id: Some(message.id.clone()),
        provider_message_id: Some(message.provider_message_id.clone()),
        direction: &message.direction,
        peer: &message.peer,
        chat: &message.chat,
        sender: message.sender.clone(),
        sender_number: message.sender_number.clone(),
        sender_jid: message.sender_jid.clone(),
        group_name: message.group_name.clone(),
        participant_id,
        chat_id,
        kind: &message.kind,
        body: message.body.clone(),
        state: message.state.clone(),
        media_mime: message.media.as_ref().and_then(|media| media.mime.clone()),
        media_size_bytes: message.media.as_ref().and_then(|media| media.size_bytes),
        media_file_name: message.media.as_ref().and_then(|media| media.file_name.clone()),
        media_refused: message.media_refused.clone(),
        sent_iso: message.created_at.clone(),
    })
    .await?;

    // The answer must not wait for the reading or the media: whatsclaw fans one message out to
    // several endpoints on a session, and a slow 2xx from this one holds up every other endpoint.
    // The row is stored, so the work can be queued after the response.
    //
    // `laravel::task::spawn`, not `tokio::spawn`: the queue needs the application context, and a
    // plain tokio task panics with "can only be used inside the application".
    let message_id = stored.id;
    let has_media = stored.media_mime.is_some() || stored.media_size_bytes.is_some();

    laravel::task::spawn(async move {
        let parsed = (ParseMessage { message_id }).dispatch().await;

        if let Err(error) = parsed {
            tracing::error!(%error, message_id, "the reading could not be queued");
        }

        if has_media {
            let fetched = (FetchMedia { message_id }).dispatch().await;

            if let Err(error) = fetched {
                tracing::error!(%error, message_id, "the media fetch could not be queued");
            }
        }
    });

    Ok(Json(json!({ "status": "accepted", "id": stored.id })))
}
