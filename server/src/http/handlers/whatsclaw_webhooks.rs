use laravel::db::AssertSqlSafe;
use laravel::model::create;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::actions::session_events::{DisconnectAction, classify_disconnect};
use crate::jobs::{FetchMedia, ParseMessage};
use crate::models::{Chat, Message, Participant, WebhookInbox};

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
    /// The group's name. A string now, always present, with "" for a name the provider does not
    /// know - so an absent name and an empty one are the same fact and neither is a name.
    #[serde(default)]
    group_name: Option<String>,
    /// Whether the provider knows the name at all, sent beside the string so a consumer does not
    /// have to read "" as a name. Absent from a provider that predates it, which is why it is an
    /// option rather than a bool.
    #[serde(default)]
    group_name_known: Option<bool>,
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

pub async fn store(request: Request) -> laravel::Result<laravel::http::Response> {
    let body = request.content().cloned().unwrap_or_default();

    let Ok(delivery) = serde_json::from_slice::<Delivery>(&body) else {
        // A delivery this consumer cannot read is terminal: a retry would send the same bytes.
        laravel::abort!(422);
    };

    match delivery.kind.as_str() {
        "message.received" => receive(&delivery, &body).await,
        "message.status" => {
            // A receipt says where an outbound message stands. It is keyed by WhatsApp's id and it
            // only ever moves the state forward; see `actions::receipts` for the ladder and why a
            // late "delivered" must not overwrite a "read".
            let message = delivery.data.get("message");

            let provider_id = message
                .and_then(|value| value.get("provider_message_id"))
                .and_then(|value| value.as_str());
            let state = message
                .and_then(|value| value.get("state"))
                .and_then(|value| value.as_str());

            let (Some(provider_id), Some(state)) = (provider_id, state) else {
                // A receipt without the two fields this server needs is not retryable: the same
                // bytes would arrive again. It is answered 2xx and recorded as unreadable.
                tracing::warn!("whatsclaw message.status without a provider id or a state");

                return Ok(accepted(json!({ "status": "ignored", "delivery": delivery.id })));
            };

            let outcome = crate::actions::receipts::record(provider_id, state).await?;

            tracing::info!(
                provider_message_id = provider_id,
                state = state,
                outcome = ?outcome,
                "whatsclaw receipt"
            );

            Ok(accepted(
                json!({ "status": "receipt", "outcome": format!("{outcome:?}"), "delivery": delivery.id }),
            ))
        }
        "status.received" => {
            // A status someone posted, not a receipt for ours. whatsclaw never stores it either
            // (contract §5), so there is nothing to write; answering 2xx keeps it delivered.
            Ok(accepted(json!({ "status": "ignored", "delivery": delivery.id })))
        }
        "session.connected" => {
            let session_id = delivery.session_id.as_deref().unwrap_or("");

            // The event is the only place the gateway says *why*, and until it was stored here it was
            // a log line: a shop whose session dropped read "connected" until a page reload happened
            // to fail its probe. A failure to store is logged rather than turned into a 500 - the
            // gateway would retry the delivery, and the retry would store it.
            if let Err(error) = crate::services::session_state::record(session_id, "connected", None, "event").await {
                tracing::error!(%error, session_id, "the session state could not be stored");
            }

            tracing::info!(session_id, "whatsclaw session connected");

            Ok(accepted(json!({ "status": "accepted" })))
        }
        "session.disconnected" => {
            let reason = delivery.data.get("reason").and_then(|value| value.as_str());

            let session_id = delivery.session_id.as_deref().unwrap_or("");

            if let Err(error) =
                crate::services::session_state::record(session_id, "disconnected", reason, "event").await
            {
                tracing::error!(%error, session_id, "the session state could not be stored");
            }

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

            Ok(accepted(json!({ "status": "accepted" })))
        }
        other => {
            tracing::info!(event = other, "whatsclaw event not handled");

            Ok(accepted(json!({ "status": "ignored", "event": other })))
        }
    }
}

/// How many times one delivery may be attempted before it is left `failed` for a person to look at.
/// An infinite retry on a post that can never be read spends the sweep's day on one row.
const MAX_ATTEMPTS: i64 = 3;

/// How long a claim may be held before the sweep gives the delivery back. Longer than one delivery's
/// work, so the sweep cannot take a row a request is still holding.
const CLAIM_TIMEOUT_SECS: i64 = 120;

fn accepted(value: serde_json::Value) -> laravel::http::Response {
    laravel::http::Response::new((laravel::http::StatusCode::OK, Json(value)))
}

fn accepted_stored(value: serde_json::Value) -> laravel::http::Response {
    laravel::http::Response::new((laravel::http::StatusCode::ACCEPTED, Json(value)))
}

fn now_epoch() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_secs() as i64)
        .unwrap_or(0)
}

/// Write the delivery down, then answer.
///
/// The row is committed before the 202 goes out: "stored" has to mean committed, or the answer is a
/// promise the process cannot keep. The work starts after the answer, keyed by this row, so a slow
/// reading delays a message instead of losing it - and the sweep can find it if this process dies.
async fn receive(delivery: &Delivery, body: &[u8]) -> laravel::Result<laravel::http::Response> {
    let text = String::from_utf8_lossy(body).to_string();

    let stored = create!(WebhookInbox {
        delivery_id: &delivery.id,
        event: &delivery.kind,
        body: &text,
        state: "stored",
        attempts: 0,
        claimed_at: Option::<i64>::None,
        claimed_by: Option::<String>::None,
        finished_at: Option::<i64>::None,
        error: Option::<String>::None,
    })
    .await;

    match stored {
        Ok(row) => {
            let inbox_id = row.id;

            // Off the request path: whatsclaw fans one message out to several endpoints, and a slow
            // answer from this one holds up every other endpoint on the session.
            laravel::task::spawn(async move {
                process(inbox_id).await;
            });

            Ok(accepted_stored(json!({ "stored": true, "delivery": delivery.id })))
        }
        Err(error) => {
            // The unique index refused a second row for this delivery id, which is what a retry is.
            let exists = WebhookInbox::query()
                .filter(WebhookInbox::delivery_id.eq(&delivery.id))
                .exists()
                .await?;

            if exists {
                return Ok(accepted(json!({ "status": "duplicate", "delivery": delivery.id })));
            }

            Err(error)
        }
    }
}

/// Take one delivery and do its work, if it is still ours to take.
///
/// The claim is one statement whose `where` refuses a row another worker already moved to
/// `processing`, so two readers cannot both pick up the same post. The follow-up read confirms the
/// claim is ours before anything is written: two offers from one message is a real row in the shop.
async fn process(inbox_id: i64) {
    let token = format!("worker-{}", now_epoch());

    let claimed = laravel::db::transaction(async |tx| {
        let query = tx.query(AssertSqlSafe(
            // Taking the row is not an attempt. An attempt is a try that came back with an answer,
            // and a worker that died or was starved never gave one - so a busy box must not spend the
            // delivery's retry budget and silently discard a message it could have read.
            "update webhook_inbox set state = 'processing', claimed_at = ?, claimed_by = ? \
             where id = ? and state in ('stored', 'failed') and attempts < ?"
                .to_owned(),
        ));

        query
            .bind(now_epoch())
            .bind(token.clone())
            .bind(inbox_id)
            .bind(MAX_ATTEMPTS)
            .statement()
            .await?;

        Ok(())
    })
    .await;

    if claimed.is_err() {
        return;
    }

    let Some(row) = WebhookInbox::query()
        .filter(WebhookInbox::id.eq(inbox_id))
        .first()
        .await
        .ok()
        .flatten()
    else {
        return;
    };

    if row.claimed_by.as_deref() != Some(token.as_str()) || row.state != "processing" {
        return;
    }

    // The stored body is what the work runs from, so a row whose bytes are unreadable is a failure
    // with a reason rather than a row that silently disappears.
    let outcome = match serde_json::from_str::<Delivery>(&row.body) {
        Ok(delivery) => ingest(delivery).await.map(|_| ()).map_err(|error| error.to_string()),
        Err(error) => Err(format!("the stored body is not a delivery: {error}")),
    };

    let _ = finish(inbox_id, outcome.err()).await;
}

/// Record how the attempt ended: `done`, or `failed` with the reason kept for whoever looks.
async fn finish(inbox_id: i64, error: Option<String>) -> laravel::Result<()> {
    let state = if error.is_some() { "failed" } else { "done" };

    laravel::db::transaction(async |tx| {
        // A failure is what spends an attempt, and only a failure that came back with a reason does.
        let mut query = tx.query(AssertSqlSafe(
            "update webhook_inbox set state = ?, error = ?, finished_at = ?, claimed_by = null, \
             attempts = attempts + ? where id = ?"
                .to_owned(),
        ));

        let spent = if error.is_some() { 1 } else { 0 };

        query = match error.clone() {
            Some(reason) => query.bind(state.to_owned()).bind(reason),
            None => query.bind(state.to_owned()).bind(Option::<String>::None),
        };

        query.bind(now_epoch()).bind(spent).bind(inbox_id).statement().await?;

        Ok(())
    })
    .await
}

/// Give back deliveries whose work never finished: stored and never started, failed and worth another
/// attempt, or claimed and then abandoned by a process that died. Answers how many it took.
pub async fn sweep() -> laravel::Result<u64> {
    let cutoff = now_epoch() - CLAIM_TIMEOUT_SECS;

    let due = laravel::db::transaction(async |tx| {
        // A claim whose worker never came back is given back first, and giving it back costs nothing:
        // the row returns to `stored` with its attempt count untouched, so the retry ladder measures
        // the message rather than how busy the machine was.
        tx.query(AssertSqlSafe(
            "update webhook_inbox set state = 'stored', claimed_at = null, claimed_by = null \
             where state = 'processing' and claimed_at <= ?"
                .to_owned(),
        ))
        .bind(cutoff)
        .statement()
        .await?;

        let query = tx.query(AssertSqlSafe(
            "select id from webhook_inbox where state in ('stored', 'failed') and attempts < ? \
             and (claimed_at is null or claimed_at <= ?) order by id"
                .to_owned(),
        ));

        let rows = query.bind(MAX_ATTEMPTS).bind(cutoff).select().await?;

        rows.iter()
            .map(|row| row.try_get::<i64>("id"))
            .collect::<laravel::Result<Vec<_>>>()
    })
    .await?;

    for id in &due {
        process(*id).await;
    }

    Ok(due.len() as u64)
}

/// How long a copy may reuse an earlier post's reading. A pharmacy cross-posts inside a trading day;
/// the same text at the same price the next morning is a new offer the shop wants counted, and a
/// changed price already keys differently. Twenty-four hours would swallow tomorrow's genuine repost.
const REUSE_WINDOW_HOURS: i64 = 12;

/// The earlier message whose reading this one may reuse, if there is one inside the window.
///
/// Returns the message id that was reused, and records it on this row so the copy says what it is:
/// a post that was seen again rather than a post somebody read.
async fn reuse_reading(message: &Message) -> laravel::Result<Option<i64>> {
    let Some(fingerprint) = message.fingerprint.as_deref() else {
        return Ok(None);
    };

    let cutoff = laravel::now().minus(REUSE_WINDOW_HOURS.hours());

    // The earliest message carrying this fingerprint owns the post; every later one points at it.
    // Ascending, not descending: a third copy must point at the same owner as the second, or the
    // sightings of one post end up hanging off each other in a chain nobody can read.
    let Some(owner) = Message::query()
        .filter(Message::fingerprint.eq(fingerprint))
        // Only ever backwards. A copy points at the post that was already there; without this the
        // two copies of one post can point at each other and the post has no owner at all, which
        // reads as two messages and no offer.
        .filter(Message::id.lt(message.id))
        .filter(Message::created_at.ge(cutoff))
        .order_by(Message::id.asc())
        .first()
        .await?
    else {
        return Ok(None);
    };

    // The earlier post does not have to have been read yet: two copies usually arrive seconds apart,
    // long before the reader has looked at either. What is reused is the post, not the timing - the
    // same text read once gives the same answer, and if the first copy turns out not to be a listing
    // then neither is this one, which is the truthful outcome rather than a second model call.

    laravel::db::transaction(async |tx| {
        tx.query(AssertSqlSafe(
            "update messages set reading_message_id = ? where id = ?".to_owned(),
        ))
        .bind(owner.id)
        .bind(message.id)
        .statement()
        .await?;

        Ok(())
    })
    .await?;

    Ok(Some(owner.id))
}

/// The participant row for a JID, created the first time that person writes. A later message fills
/// in a name or a number that an earlier one did not carry.
async fn participant_for(jid: &str, number: Option<&str>, name: Option<&str>) -> laravel::Result<i64> {
    if let Some(existing) = Participant::query().filter(Participant::jid.eq(jid)).first().await? {
        return Ok(existing.id);
    }

    // Two messages from one person can be in flight together, and both can find no row and both try
    // to write one. The second loses on the unique index; it has not failed, it has been beaten to it
    // by a row that says exactly what it was going to say, so it reads that row instead.
    match create!(Participant {
        jid,
        number: number.map(str::to_owned),
        name: name.map(str::to_owned),
    })
    .await
    {
        Ok(created) => Ok(created.id),
        Err(error) => match Participant::query().filter(Participant::jid.eq(jid)).first().await? {
            Some(existing) => Ok(existing.id),
            None => Err(error),
        },
    }
}

/// The chat row for a JID. `group` is decided by the JID's shape, not by whether a name arrived:
/// a group whose name the gateway did not know is still a group.
///
/// A name that arrives later fills a name that was never known, and does not replace one that was.
/// The two cases look the same from the wire and are not the same fact: the first message from a group
/// often carries `group_name: ""` because the gateway has not cached the name yet, and every message
/// after it carries the name - so returning early on an existing row left that group called "Unknown
/// group" on every screen for as long as the row lived, with the name sitting in the next delivery.
/// A group renamed in WhatsApp, on the other hand, keeps the name it had when this shop first saw it,
/// because a name that changes under a record people read is worse than an old one.
async fn chat_for(jid: &str, name: Option<&str>, group: bool) -> laravel::Result<i64> {
    if let Some(existing) = Chat::query().filter(Chat::jid.eq(jid)).first().await? {
        let existing_id = existing.id;
        let known = existing.name.as_deref().map(str::trim).unwrap_or_default();
        let arriving = name.map(str::trim).unwrap_or_default();

        if known.is_empty() && !arriving.is_empty() {
            let arriving = arriving.to_owned();

            laravel::db::transaction(async |tx| {
                use laravel::db::AssertSqlSafe;

                // The `is null or trim(name) = ''` is the guard, not decoration: two deliveries for
                // the same new group can arrive at once, and the second must not overwrite a name the
                // first has just written with the one it carried.
                tx.query(AssertSqlSafe(
                    "update chats set name = ? where id = ? and (name is null or trim(name) = '')".to_owned(),
                ))
                .bind(arriving.clone())
                .bind(existing_id)
                .statement()
                .await?;

                Ok(())
            })
            .await?;
        }

        return Ok(existing_id);
    }

    match create!(Chat {
        jid,
        kind: if group { "group" } else { "direct" },
        name: name.map(str::to_owned),
    })
    .await
    {
        Ok(created) => Ok(created.id),
        Err(error) => match Chat::query().filter(Chat::jid.eq(jid)).first().await? {
            Some(existing) => Ok(existing.id),
            None => Err(error),
        },
    }
}

async fn ingest(delivery: Delivery) -> laravel::Result<Json<serde_json::Value>> {
    let Ok(message) = serde_json::from_value::<Inbound>(delivery.data.get("message").cloned().unwrap_or_default())
    else {
        laravel::abort!(422);
    };

    // An outbound message is not a post. whatsclaw echoes what this app sent back to its webhooks,
    // and reading our own words as a shop's message would put medicine on the board that the shop
    // never offered - PharmaBridge refuses the same case for the same reason. The delivery is
    // recorded and answered rather than retried, because nothing about it changes on a second try.
    if message.direction != "inbound" {
        return Ok(Json(json!({
            "status": "ignored",
            "reason": "outbound",
            "delivery": delivery.id,
        })));
    }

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

    // The name as the app will use it: a name the provider knows, or nothing. "" and
    // `group_name_known: false` are both "unknown" - the wire sends the empty string now rather than
    // null, so a reader that only checked for null would store a blank name and every screen would
    // print it, and the fallback those screens have for a missing name is the raw JID. Storing none
    // is what makes "unknown" reachable at all.
    let group_name: Option<String> = message
        .group_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .filter(|_| message.group_name_known != Some(false))
        .map(str::to_owned);

    let chat_id = Some(chat_for(&message.chat, group_name.as_deref(), message.chat.ends_with("@g.us")).await?);

    let stored = create!(Message {
        external_id: Some(message.id.clone()),
        provider_message_id: Some(message.provider_message_id.clone()),
        direction: &message.direction,
        peer: &message.peer,
        chat: &message.chat,
        sender: message.sender.clone(),
        sender_number: message.sender_number.clone(),
        sender_jid: message.sender_jid.clone(),
        group_name: group_name.clone(),
        participant_id,
        chat_id,
        kind: &message.kind,
        body: message.body.clone(),
        // Computed here, from the content only, because the decision that skips a model call has to
        // be made before the reader is allowed to spend one - and it must not depend on anything the
        // reader produced.
        fingerprint: Some(crate::services::fingerprint::of(
            message.sender_number.as_deref().unwrap_or(""),
            message.body.as_deref().unwrap_or(""),
        )),
        reading_message_id: Option::<i64>::None,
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

    // The same shop posts the same text in several groups, and each copy is its own message because
    // each really was posted in that group. What must not happen twice is the reading: one post is
    // one offer, and one model call. So a copy that matches an earlier post's fingerprint inside the
    // window reuses that post's reading instead of being read again.
    let reused = reuse_reading(&stored).await?;

    laravel::task::spawn(async move {
        if reused.is_none() {
            let parsed = (ParseMessage { message_id }).dispatch().await;

            if let Err(error) = parsed {
                tracing::error!(%error, message_id, "the reading could not be queued");
            }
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
