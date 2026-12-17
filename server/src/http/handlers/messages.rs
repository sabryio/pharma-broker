use laravel::config::Section;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::config::Whatsclaw;
use crate::http::pages::{MessageQuery, page_size};
use crate::jobs::ParseMessage;
use crate::models::{Message, MessageReading, Offer, Request};
use crate::services::whatsclaw_send::{SendError, send_text};

/// One message, with its media flags, for the detail panel.
pub async fn show(message: Message) -> Json<Message> {
    Json(message)
}

/// Delete a message nothing depends on.
///
/// 409 when the reading already produced an offer or a request: those are the shop's work, and
/// deleting the post under them would leave a row nobody can explain.
pub async fn destroy(message: Message) -> laravel::Result<Json<serde_json::Value>> {
    if message_is_load_bearing(message.id).await? {
        laravel::abort!(409);
    }

    message.delete().await?;

    Ok(Json(json!({ "deleted": true })))
}

/// Whether an offer or a request hangs off this message. One rule, used by the single delete and by
/// the bulk one, so the two cannot drift apart.
async fn message_is_load_bearing(id: i64) -> laravel::Result<bool> {
    let offers = Offer::query().filter(Offer::message_id.eq(id)).count().await?;
    let requests = Request::query().filter(Request::message_id.eq(id)).count().await?;

    Ok(offers > 0 || requests > 0)
}

/// Read one message again. The reading runs on the queue, so this answers once it is queued rather
/// than holding the request open for a model call.
pub async fn reparse(message: Message) -> Json<serde_json::Value> {
    let message_id = message.id;

    laravel::task::spawn(async move {
        if let Err(error) = (ParseMessage { message_id }).dispatch().await {
            tracing::error!(%error, message_id, "the re-read could not be queued");
        }
    });

    Json(json!({ "queued": true, "id": message_id }))
}

/// Ids to act on in one call.
#[laravel::input]
#[validate(anyone)]
pub struct BulkForm {
    #[validate(required)]
    pub ids: Vec<i64>,
}

/// What became of each id: the ones that worked and the ones that did not, with the code why.
fn outcome(succeeded: Vec<i64>, failed: Vec<(i64, &'static str)>) -> serde_json::Value {
    json!({
        "succeeded": succeeded.iter().map(|id| id.to_string()).collect::<Vec<_>>(),
        "failed": failed
            .iter()
            .map(|(id, code)| json!({ "id": id.to_string(), "error": code }))
            .collect::<Vec<_>>(),
    })
}

/// Delete several messages, each on its own: one that is behind an offer does not stop the rest.
pub async fn bulk_destroy(Valid(form): Valid<BulkForm>) -> laravel::Result<Json<serde_json::Value>> {
    let mut succeeded = Vec::new();
    let mut failed = Vec::new();

    for id in form.ids {
        let Some(message) = Message::query().filter(Message::id.eq(id)).first().await? else {
            failed.push((id, "not_found"));

            continue;
        };

        if message_is_load_bearing(message.id).await? {
            failed.push((id, "conflict"));

            continue;
        }

        message.delete().await?;
        succeeded.push(id);
    }

    Ok(Json(outcome(succeeded, failed)))
}

/// Queue a fresh reading for several messages.
pub async fn bulk_reparse(Valid(form): Valid<BulkForm>) -> laravel::Result<Json<serde_json::Value>> {
    let mut succeeded = Vec::new();
    let mut failed = Vec::new();

    for id in form.ids {
        if Message::query().filter(Message::id.eq(id)).exists().await? {
            succeeded.push(id);

            laravel::task::spawn(async move {
                if let Err(error) = (ParseMessage { message_id: id }).dispatch().await {
                    tracing::error!(%error, message_id = id, "a re-read could not be queued");
                }
            });
        } else {
            failed.push((id, "not_found"));
        }
    }

    Ok(Json(outcome(succeeded, failed)))
}

/// A text to send: the number as the operator typed it, and the words.
#[laravel::input]
#[validate(anyone)]
pub struct SendForm {
    #[validate(required)]
    pub to: String,
    #[validate(required)]
    pub text: String,
    /// The caller's key, so a repeated request does not send twice.
    pub idempotency_key: Option<String>,
}

/// A message as a list shows it: the row, plus what its readings say. `processed` is computed from
/// the reading existing rather than stored, so it cannot drift from the reading it describes.
#[derive(serde::Serialize)]
pub struct MessageRow {
    #[serde(flatten)]
    message: Message,
    processed: bool,
    reading_error: Option<String>,
}

pub async fn index(
    Query(query): Query<MessageQuery>,
) -> laravel::Result<Json<laravel::pagination::Paginator<MessageRow>>> {
    let mut messages = Message::query();

    if !query.search.trim().is_empty() {
        let pattern = format!("%{}%", query.search.trim());

        messages = messages.filter(laravel::db::any([
            Message::body.like(pattern.clone()),
            Message::peer.like(pattern.clone()),
            Message::chat.like(pattern),
        ]));
    }

    let messages = if query.sort == "asc" {
        messages.order_by(Message::id.asc())
    } else {
        messages.order_by(Message::id.desc())
    }
    .paginate(page_size(query.per_page))
    .await?;

    let (total, per_page, current_page) = (messages.total(), messages.per_page(), messages.current_page());
    let ids: Vec<i64> = messages.items().iter().map(|message| message.id).collect();

    // One query for the whole page, not one per row.
    let mut readings: std::collections::HashMap<i64, Option<String>> = std::collections::HashMap::new();

    if !ids.is_empty() {
        let rows = MessageReading::query()
            .filter(laravel::db::any(
                ids.iter().map(|id| MessageReading::message_id.eq(*id)),
            ))
            .get()
            .await?;

        for reading in rows {
            readings.insert(reading.message_id, reading.error);
        }
    }

    let rows = messages
        .into_items()
        .into_iter()
        .map(|message| {
            let reading = readings.get(&message.id);

            MessageRow {
                processed: reading.is_some(),
                reading_error: reading.cloned().flatten(),
                message,
            }
        })
        .collect();

    Ok(Json(laravel::pagination::Paginator::new(
        rows,
        total,
        per_page,
        current_page,
    )))
}

/// Send one text and record the outcome on a message row.
///
/// The row is written once, after the gateway answers, so the whatsclaw id and the sent state are
/// the same write: a receipt can never match a message that was never sent. A send that fails still
/// gets a row, carrying the code the screen shows, because "did it go?" is answered from the row.
pub async fn store(
    config: Section<Whatsclaw>,
    Valid(form): Valid<SendForm>,
) -> laravel::Result<Json<serde_json::Value>> {
    let outcome = send_text(
        &config.base_url,
        &config.session_key,
        &form.to,
        &form.text,
        form.idempotency_key.as_deref(),
    )
    .await;

    let (state, external_id, provider_message_id, send_error, detail) = match &outcome {
        Ok(receipt) => (
            receipt.state.clone(),
            Some(receipt.id.clone()),
            Some(receipt.message_id.clone()),
            None,
            None,
        ),
        Err(error) => (
            "failed".to_owned(),
            None,
            None,
            Some(error.code().to_owned()),
            Some(match error {
                SendError::BadRequest(detail) | SendError::Failed(detail) => detail.clone(),
                other => other.code().to_owned(),
            }),
        ),
    };

    let stored = create!(Message {
        external_id: external_id.clone(),
        provider_message_id: provider_message_id.clone(),
        direction: "out",
        peer: form.to.clone(),
        chat: form.to.clone(),
        kind: "text",
        body: Some(form.text.clone()),
        state: Some(state.clone()),
        send_error: send_error.clone(),
        sent_iso: match &outcome {
            Ok(receipt) => receipt.timestamp.clone(),
            Err(_) => None,
        },
    })
    .await?;

    Ok(Json(json!({
        "id": stored.id,
        "whatsclaw_id": external_id,
        "message_id": provider_message_id,
        "state": state,
        "duplicate": matches!(&outcome, Ok(receipt) if receipt.duplicate),
        "error_code": send_error,
        "detail": detail,
    })))
}
