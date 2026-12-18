//! What happened in this app, recorded where it happened.
//!
//! One function, so every recorded decision looks the same and a screen can render them without
//! knowing which handler wrote the row. An action that is not recorded is a decision nobody can
//! explain later, so the callers are listed in PROGRESS rather than left to be discovered.

use laravel::prelude::*;

/// Record that `actor` did `action` to `subject`, with whatever words went with it.
///
/// A failure here does not undo the decision it describes: the write that already happened stands,
/// and the error is logged rather than turning a successful confirmation into a 500.
pub async fn record(actor: Option<i64>, action: &str, subject_type: &str, subject_id: i64, detail: Option<String>) {
    let written = laravel::db::transaction(async |tx| {
        let mut query = tx.query(laravel::db::AssertSqlSafe(
            "insert into audit_events (actor_id, action, subject_type, subject_id, detail, created_at, updated_at) values (?, ?, ?, ?, ?, ?, ?)",
        ));

        query = match actor {
            Some(id) => query.bind(id),
            None => query.bind(Option::<i64>::None),
        };

        query = query.bind(action.to_owned()).bind(subject_type.to_owned()).bind(subject_id);

        query = match detail {
            Some(text) => query.bind(text),
            None => query.bind(Option::<String>::None),
        };

        // The app's clock, in UTC, written with its zone. `current_timestamp` would write a zone-less
        // "2026-12-17 16:38:17" that a browser reads as local time, and a Cairo reviewer would see a
        // decision made at 18:38 as 16:38.
        let at = laravel::now().timestamp();

        query = query.bind(at).bind(at);

        query.statement().await?;

        Ok(())
    })
    .await;

    if let Err(error) = written {
        tracing::error!(%error, action, subject_type, subject_id, "the audit row could not be written");
    }
}

/// The recorded events, newest first, with the name of whoever made each decision.
///
/// The name is joined here rather than looked up per row on the screen: a supervision list that has to
/// ask again for every line is the reason such a list ends up showing ids.
pub async fn index() -> laravel::Result<Json<serde_json::Value>> {
    // One named number, so changing the feed's length is one edit rather than a literal in a query.
    const RECENT: usize = 200;

    let sql = format!(
        "select a.id, a.actor_id, u.name as actor_name, a.action, a.subject_type, a.subject_id, a.detail, a.created_at
         from audit_events a left join users u on u.id = a.actor_id
         order by a.id desc limit {RECENT}"
    );

    let (events, unreadable, covered) = laravel::db::transaction(async |tx| {
        let rows = tx.query(laravel::db::AssertSqlSafe(sql.clone())).select().await?;
        let covered = rows.len();
        let mut events = Vec::with_capacity(covered);
        let mut unreadable = Vec::new();

        // Row by row: one value the reader refuses used to fail the whole feed, and supervision then
        // saw an error where the record of what was decided belongs. The id is read first, so a row
        // this version cannot read is named instead of dropped.
        for row in rows.iter() {
            let id = row.try_get::<i64>("id").unwrap_or(-1);

            let decoded = (|| {
                Ok::<serde_json::Value, laravel::Error>(serde_json::json!({
                    "id": row.try_get::<i64>("id")?,
                    "actor_id": row.try_get::<Option<i64>>("actor_id")?,
                    "actor_name": row.try_get::<Option<String>>("actor_name")?,
                    "action": row.try_get::<String>("action")?,
                    "subject_type": row.try_get::<String>("subject_type")?,
                    "subject_id": row.try_get::<i64>("subject_id")?,
                    "detail": row.try_get::<Option<String>>("detail")?,
                    "created_at": row.try_get::<laravel::time::Timestamp>("created_at")?,
                }))
            })();

            match decoded {
                Ok(event) => events.push(event),
                Err(_) => unreadable.push(id),
            }
        }

        Ok((events, unreadable, covered))
    })
    .await?;

    Ok(Json(serde_json::json!({
        "data": events,
        // Events this feed could not read, by id. Empty is the normal answer.
        "unreadable": unreadable,
        // How many rows the feed covers, not how many decoded: a row that failed is still an event.
        "total": covered,
    })))
}
