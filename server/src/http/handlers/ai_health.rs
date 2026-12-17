use laravel::config::Section;
use laravel::prelude::*;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::AiParser;

/// One reading, as the health screen needs it.
#[derive(Serialize)]
struct Reading {
    source: Option<String>,
    model: Option<String>,
    medication_name: Option<String>,
    error: Option<String>,
    created_at: Option<String>,
}

/// What this server can honestly say about the reader.
///
/// The question a shop actually asks is "will this find my offers", and the answer is not "0 errors":
/// with no model configured every message can still be read by the deterministic reader, come back
/// processed, and produce no offer or request at all. So the state is named plainly - `no_model`,
/// `failing`, `idle` or `answering` - and the last success sits next to it.
///
/// There is no circuit breaker or retry queue to report: those were the Go bridge's machinery, and
/// the rewrite queues a reading instead of retrying it in place.
pub async fn show(parser: Section<AiParser>) -> laravel::Result<Json<serde_json::Value>> {
    let (attempt, success) = laravel::db::transaction(async |tx| {
        let last = tx
            .query(laravel::db::AssertSqlSafe(
                "select source, model, medication_name, error, created_at from message_readings \
                 order by id desc limit 1",
            ))
            .select()
            .await?;
        let worked = tx
            .query(laravel::db::AssertSqlSafe(
                "select source, model, medication_name, error, created_at from message_readings \
                 where medication_name is not null order by id desc limit 1",
            ))
            .select()
            .await?;

        let read = |row: &laravel::db::Row| -> laravel::Result<Reading> {
            Ok(Reading {
                source: row.try_get("source")?,
                model: row.try_get("model")?,
                medication_name: row.try_get("medication_name")?,
                error: row.try_get("error")?,
                created_at: row.try_get("created_at")?,
            })
        };

        let attempt = match last.first() {
            Some(row) => Some(read(row)?),
            None => None,
        };
        let success = match worked.first() {
            Some(row) => Some(read(row)?),
            None => None,
        };

        Ok((attempt, success))
    })
    .await?;

    let configured = parser.base_url.is_some();
    let failing = attempt
        .as_ref()
        .map(|reading| reading.error.is_some() && reading.medication_name.is_none())
        .unwrap_or(false);

    let state = if !configured {
        "no_model"
    } else if failing {
        "failing"
    } else if attempt.is_none() {
        "idle"
    } else {
        "answering"
    };

    // Whether the queue is being drained. A worker leaves no heartbeat, so the signal is the jobs
    // themselves: a job that has been waiting more than two minutes means nothing is taking them.
    // The rule is the age of the oldest waiting job, not a count - a busy worker briefly holds rows
    // and must not look broken for it.
    let (pending, stalled) = laravel::db::transaction(async |tx| {
        let cutoff = laravel::now().minus(2.minutes());

        let rows = tx
            .query(laravel::db::AssertSqlSafe(
                "select count(*) as pending, sum(case when available_at <= ? then 1 else 0 end) as stalled from jobs"
                    .to_owned(),
            ))
            .bind(cutoff)
            .select()
            .await?;

        let row = rows.first();

        Ok((
            row.and_then(|row| row.try_get::<i64>("pending").ok()).unwrap_or(0),
            row.and_then(|row| row.try_get::<i64>("stalled").ok()).unwrap_or(0) > 0,
        ))
    })
    .await?;

    Ok(Json(serde_json::json!({
        "state": state,
        "configured": configured,
        "queue": { "pending": pending, "stalled": stalled },
        "model": parser.model,
        "prompt_version": parser.prompt_version,
        "last_attempt": attempt,
        "last_success": success,
    })))
}
