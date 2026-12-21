use laravel::config::Section;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::config::Whatsclaw;
use crate::http::pages::{MessageQuery, last_page, page_size};
use crate::http::partial::{Partial, placeholders, read};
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
pub async fn destroy(
    user: Authenticated<crate::models::User>,
    message: Message,
) -> laravel::Result<Json<serde_json::Value>> {
    let message_id = message.id;

    if message_is_load_bearing(message_id).await? {
        laravel::abort!(409);
    }

    // What went, in words that outlive the row: the gateway's own id, where it came from, and the
    // first of what it said. A deletion recorded as "message.deleted id 812" is a record nobody can
    // use a year later - the row is gone, and the id points at nothing.
    let mut detail = format!("from {} ({})", message.chat, message.peer);

    if let Some(external) = message.external_id.clone() {
        detail.push_str(&format!(", gateway id {external}"));
    }

    if let Some(body) = message.body.as_deref() {
        let excerpt: String = body.chars().take(120).collect();
        let ellipsis = if body.chars().count() > 120 { "…" } else { "" };
        detail.push_str(&format!(": \"{excerpt}{ellipsis}\""));
    }

    message.delete().await?;

    crate::audit::record(
        Some(user.id as i64),
        "message.deleted",
        "message",
        message_id,
        Some(detail),
    )
    .await;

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

/// The ids of messages whose reading failed. Reads the same join as the list, so "failed" means the
/// same thing in both places.
pub async fn failed() -> laravel::Result<Json<Vec<String>>> {
    let sql = format!("select m.id as id {READINGS_JOIN} where r.reading_error is not null order by m.id desc");

    let ids = laravel::db::transaction(async |tx| {
        let rows = tx.query(laravel::db::AssertSqlSafe(sql.clone())).select().await?;

        rows.iter()
            .map(|row| row.try_get::<i64>("id").map(|id| id.to_string()))
            .collect::<laravel::Result<Vec<_>>>()
    })
    .await?;

    Ok(Json(ids))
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

/// The one definition of "this message has been read": a reading exists for it, and it found
/// something. A reading that recorded why the model did not answer still counts as read when the
/// deterministic reader understood the message; `reading_error` is set only when nothing did.
///
/// The list's filter, the row's flag and the failed-message list all read this join, so there is one
/// description of the word. It is a subquery rather than a plain join because a message can have
/// several readings and a join would multiply its row.
pub(crate) const READINGS_JOIN: &str = "from messages m left join (select message_id, count(*) as readings, \
     min(case when medication_name is null then coalesce(error, 'unread') end) as reading_error \
     from message_readings group by message_id) r on r.message_id = m.id";

/// A message as a list shows it: the row, plus what its readings say. `processed` is computed from
/// the reading existing rather than stored, so it cannot drift from the reading it describes.
#[derive(serde::Serialize)]
pub struct MessageRow {
    #[serde(flatten)]
    message: Message,
    processed: bool,
    reading_error: Option<String>,
    /// What this post produced. Counted in SQL from the offers and requests that point at it, so the
    /// list cannot claim an item the shop does not hold.
    offer_count: i64,
    request_count: i64,
}

/// The page of messages a request asks for, filtered, ordered and counted in SQL.
pub async fn index(Query(query): Query<MessageQuery>) -> laravel::Result<Json<serde_json::Value>> {
    let per_page = page_size(query.per_page) as i64;
    let page = laravel::pagination::current_page().max(1) as i64;
    let offset = (page - 1) * per_page;

    let mut conditions: Vec<String> = Vec::new();
    let mut binds: Vec<String> = Vec::new();

    if !query.search.trim().is_empty() {
        conditions.push("(m.body like ? or m.peer like ? or m.chat like ?)".to_owned());
        let pattern = format!("%{}%", query.search.trim());
        binds.extend([pattern.clone(), pattern.clone(), pattern]);
    }

    match query.status.as_str() {
        "processed" => conditions.push("r.readings is not null".to_owned()),
        "unprocessed" => conditions.push("r.readings is null".to_owned()),
        "error" => conditions.push("r.reading_error is not null".to_owned()),
        _ => {}
    }

    if !query.from.trim().is_empty() {
        conditions.push("m.created_at >= ?".to_owned());
        binds.push(query.from.trim().to_owned());
    }

    if !query.to.trim().is_empty() {
        conditions.push("m.created_at <= ?".to_owned());
        binds.push(query.to.trim().to_owned());
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!(" where {}", conditions.join(" and "))
    };

    let order = if query.sort == "asc" { "asc" } else { "desc" };
    let page_sql = format!(
        "select m.id as id, case when r.readings is null then 0 else 1 end as processed, \
         r.reading_error as reading_error, \
         (select count(*) from offers o where o.message_id = m.id) as offer_count, \
         (select count(*) from requests q where q.message_id = m.id) as request_count \
         {READINGS_JOIN}{where_clause} order by m.id {order} limit ? offset ?"
    );
    let count_sql = format!("select count(*) as total {READINGS_JOIN}{where_clause}");

    let (found, total) = laravel::db::transaction(async |tx| {
        let mut counted = tx.query(laravel::db::AssertSqlSafe(count_sql.clone()));

        for value in &binds {
            counted = counted.bind(value.clone());
        }

        let total: i64 = counted
            .select()
            .await?
            .first()
            .map(|row| row.try_get::<i64>("total"))
            .transpose()?
            .unwrap_or(0);

        let mut paged = tx.query(laravel::db::AssertSqlSafe(page_sql.clone()));

        for value in &binds {
            paged = paged.bind(value.clone());
        }

        let rows = paged.bind(per_page).bind(offset).select().await?;
        let mut found = Vec::new();

        for row in &rows {
            found.push((
                row.try_get::<i64>("id")?,
                row.try_get::<i64>("processed")? != 0,
                row.try_get::<Option<String>>("reading_error")?,
                row.try_get::<i64>("offer_count")?,
                row.try_get::<i64>("request_count")?,
            ));
        }

        Ok((found, total))
    })
    .await?;

    // The rows themselves come from the model, so the column list lives in one place; the raw query
    // only decided which ids are on this page and what their readings say.
    let ids: Vec<i64> = found.iter().map(|(id, _, _, _, _)| *id).collect();

    // Read one row at a time, so a single value the decoder refuses costs that row and not the page.
    // Decoding the page as a set is what used to turn one bad value into an empty list, and the id is
    // already known here - so a row this version cannot read is named instead of dropped.
    let messages = if ids.is_empty() {
        Partial {
            rows: Vec::new(),
            failed: Vec::new(),
        }
    } else {
        read::<Message>(
            format!("select * from messages where id in ({})", placeholders(ids.len())),
            ids,
        )
        .await?
    };

    // The loop below is the one place a row is called unreadable: every id on this page is in
    // `found`, so an id missing from the decoded rows is exactly a row that could not be read. Taking
    // the reader's own `failed` list as well would name the same id twice.
    let mut unreadable: Vec<i64> = Vec::new();
    let mut decoded = messages.rows;
    let mut rows: Vec<MessageRow> = Vec::new();

    for (id, processed, reading_error, offer_count, request_count) in found {
        let Some(position) = decoded.iter().position(|message| message.id == id) else {
            unreadable.push(id);
            continue;
        };

        rows.push(MessageRow {
            message: decoded.remove(position),
            processed,
            reading_error,
            offer_count,
            request_count,
        });
    }

    Ok(Json(json!({
        "data": rows,
        // Messages this page could not read, by id. Empty is the normal answer; a number here means
        // the page must say so rather than show a list that is quietly one row short.
        "unreadable": unreadable,
        "total": total,
        "per_page": per_page,
        "current_page": page,
        "last_page": last_page(total as u64, per_page as u64),
    })))
}

/// The ids of messages whose reading failed. Reads the same join as the list, so "failed" means the
/// same thing in both places.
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

    let (stored, already_stored) = record(
        &form,
        external_id.clone(),
        provider_message_id.clone(),
        state.clone(),
        send_error.clone(),
        match &outcome {
            Ok(receipt) => receipt.timestamp.clone(),
            Err(_) => None,
        },
    )
    .await?;

    Ok(Json(json!({
        "id": stored.id,
        "whatsclaw_id": external_id,
        "message_id": provider_message_id,
        "state": state,
        "duplicate": already_stored || matches!(&outcome, Ok(receipt) if receipt.duplicate),
        "error_code": send_error,
        "detail": detail,
    })))
}

/// Write the outbound row, or answer with the one that is already there.
///
/// A send that comes back with an id this server has already stored is not an error: it is the same
/// send, either because the gateway honoured the idempotency key or because the caller retried. The
/// row's id is unique, so the plain insert used to answer 500 - and a shopkeeper whose reply had in
/// fact gone out was told it failed, which is the worst of both answers.
async fn record(
    form: &SendForm,
    external_id: Option<String>,
    provider_message_id: Option<String>,
    state: String,
    send_error: Option<String>,
    sent_iso: Option<String>,
) -> laravel::Result<(Message, bool)> {
    let written = create!(Message {
        external_id: external_id.clone(),
        provider_message_id,
        direction: "out",
        peer: form.to.clone(),
        chat: form.to.clone(),
        kind: "text",
        body: Some(form.text.clone()),
        state: Some(state),
        send_error,
        sent_iso,
    })
    .await;

    let stored = match written {
        Ok(row) => row,
        Err(error) => {
            let Some(id) = external_id.as_deref() else {
                return Err(error);
            };

            match Message::query().filter(Message::external_id.eq(id)).first().await? {
                Some(existing) => return Ok((existing, true)),
                None => return Err(error),
            }
        }
    };

    Ok((stored, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same send arriving twice is one row, not a 500.
    ///
    /// Red if `record` goes back to a plain insert: the second call returns the unique-violation
    /// error and the screen tells the shopkeeper their reply failed - after it went out.
    #[tokio::test]
    async fn a_send_that_lands_twice_is_one_row_and_not_an_error() {
        let app = crate::testing::create();

        app.scope(async || {
            let form = SendForm {
                to: "201000000002".to_owned(),
                text: "هل العرض ما زال متاحاً؟".to_owned(),
                idempotency_key: Some("compose-1".to_owned()),
            };

            let (first, first_duplicate) = record(
                &form,
                Some("wa-out-dup".to_owned()),
                Some("wamid.out.dup".to_owned()),
                "sent".to_owned(),
                None,
                Some("2026-12-18T12:00:00Z".to_owned()),
            )
            .await
            .unwrap();

            let (second, second_duplicate) = record(
                &form,
                Some("wa-out-dup".to_owned()),
                Some("wamid.out.dup".to_owned()),
                "sent".to_owned(),
                None,
                Some("2026-12-18T12:00:00Z".to_owned()),
            )
            .await
            .unwrap();

            assert!(!first_duplicate);
            assert!(second_duplicate, "the second write must report the row that exists");
            assert_eq!(first.id, second.id, "the same send is one row");

            let rows: u64 = laravel::db::table("messages").count().await.unwrap();

            assert_eq!(rows, 1);
        })
        .await;
    }
}
