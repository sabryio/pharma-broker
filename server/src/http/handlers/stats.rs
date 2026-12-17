//! The dashboard's numbers.
//!
//! Every figure here is counted from the tables the lists read, in one statement, so a card cannot
//! disagree with the page behind it. A figure that nothing can count is not returned at all: a
//! dashboard that prints a plausible number it did not compute is worse than one that prints nothing.

use laravel::prelude::*;

use crate::http::handlers::messages::READINGS_JOIN;

/// Counts for the dashboard: how much is in the shop, and how much of it still needs a person.
pub async fn index() -> laravel::Result<Json<serde_json::Value>> {
    let sql = format!(
        "select
            (select count(*) from offers) as offers,
            (select count(*) from requests) as requests,
            (select count(*) from matches where status = 'pending') as matches_pending,
            (select count(*) from matches where status = 'confirmed') as matches_confirmed,
            (select count(*) from matches where status = 'rejected') as matches_rejected,
            (select count(*) from master_medications) as medications,
            count(*) as messages,
            sum(case when r.readings is null then 1 else 0 end) as messages_unread
         {READINGS_JOIN}"
    );

    let stats = laravel::db::transaction(async |tx| {
        let rows = tx.query(laravel::db::AssertSqlSafe(sql.clone())).select().await?;

        let row = rows
            .first()
            .ok_or_else(|| laravel::Error::msg("the stats query answered no row"))?;

        Ok(serde_json::json!({
            "offers": row.try_get::<i64>("offers")?,
            "requests": row.try_get::<i64>("requests")?,
            "matches_pending": row.try_get::<i64>("matches_pending")?,
            "matches_confirmed": row.try_get::<i64>("matches_confirmed")?,
            "matches_rejected": row.try_get::<i64>("matches_rejected")?,
            "medications": row.try_get::<i64>("medications")?,
            "messages": row.try_get::<i64>("messages")?,
            "messages_unread": row.try_get::<Option<i64>>("messages_unread")?.unwrap_or(0),
        }))
    })
    .await?;

    Ok(Json(stats))
}
