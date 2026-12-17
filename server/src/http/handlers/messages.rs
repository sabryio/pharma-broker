use laravel::config::Section;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::config::Whatsclaw;
use crate::jobs::ParseMessage;
use crate::models::{Message, Offer, Request};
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
    let offers = Offer::query().filter(Offer::message_id.eq(message.id)).count().await?;
    let requests = Request::query()
        .filter(Request::message_id.eq(message.id))
        .count()
        .await?;

    if offers > 0 || requests > 0 {
        laravel::abort!(409);
    }

    message.delete().await?;

    Ok(Json(json!({ "deleted": true })))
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

pub async fn index(
    Query(query): Query<crate::http::pages::PageQuery>,
) -> laravel::Result<Json<laravel::pagination::Paginator<Message>>> {
    let messages = Message::query()
        .order_by(Message::id.desc())
        .paginate(crate::http::pages::page_size(query.per_page))
        .await?;

    Ok(Json(messages))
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
