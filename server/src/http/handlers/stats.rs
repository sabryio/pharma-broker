//! The dashboard's numbers.
//!
//! Every figure here is counted from the tables the lists read, in one statement, so a card cannot
//! disagree with the page behind it. A figure that nothing can count is not returned at all: a
//! dashboard that prints a plausible number it did not compute is worse than one that prints nothing.

use std::collections::BTreeMap;

use laravel::prelude::*;

use crate::http::handlers::messages::READINGS_JOIN;
use crate::http::pages::SeriesQuery;

/// How many days the dashboard's series covers.
const SERIES_DAYS: i64 = 14;

/// Counts for the dashboard: how much is in the shop, and how much of it still needs a person.
pub async fn index(Query(query): Query<SeriesQuery>) -> laravel::Result<Json<serde_json::Value>> {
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

    // The series rides beside the counts rather than inside a wrapper, so the cards read the same
    // fields they always did and only the chart knows about the extra key.
    let mut body = stats;

    body["series"] = series(&query.tz).await?;

    Ok(Json(body))
}

/// Offers and requests per day, for the last fortnight, in the zone the caller names.
///
/// The bucketing happens here rather than in SQL on purpose: `strftime` is SQLite and `date_trunc` is
/// Postgres, so a bucketed query would break on whichever driver the other environment uses - and a
/// day computed in UTC would put a Cairo evening's offers on the next day's row.
async fn series(zone_name: &str) -> laravel::Result<serde_json::Value> {
    let zone_name = if zone_name.trim().is_empty() {
        "UTC"
    } else {
        zone_name.trim()
    };
    let zone = laravel::time::tz::TimeZone::get(zone_name).map_err(jiff_error)?;

    let today = laravel::now().in_tz(zone_name).map_err(jiff_error)?.date();
    let first = today
        .checked_sub(laravel::time::Span::new().days(SERIES_DAYS - 1))
        .map_err(jiff_error)?;
    let cutoff = first.to_zoned_datetime(zone).map_err(jiff_error)?.timestamp();

    let offers = counts_by_day("offers", cutoff, zone_name).await?;
    let requests = counts_by_day("requests", cutoff, zone_name).await?;

    let mut days = Vec::with_capacity(SERIES_DAYS as usize);

    for offset in 0..SERIES_DAYS {
        let date = first
            .checked_add(laravel::time::Span::new().days(offset))
            .map_err(jiff_error)?
            .to_string();
        let count = |by_day: &BTreeMap<String, i64>| by_day.get(&date).copied().unwrap_or(0);

        days.push(serde_json::json!({
            "date": date,
            "offers": count(&offers),
            "requests": count(&requests),
        }));
    }

    Ok(serde_json::json!({ "days": days }))
}

/// Rows of one table created since `cutoff`, counted by the calendar day they fall on in `zone_name`.
async fn counts_by_day(
    table: &str,
    cutoff: laravel::time::Timestamp,
    zone_name: &str,
) -> laravel::Result<BTreeMap<String, i64>> {
    let sql = format!("select created_at from {table} where created_at >= ?");

    let mut by_day: BTreeMap<String, i64> = BTreeMap::new();

    laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe(sql.clone()))
            .bind(cutoff)
            .select()
            .await?;

        for row in rows {
            let at = row.try_get::<laravel::time::Timestamp>("created_at")?;
            let date = at.in_tz(zone_name).map_err(jiff_error)?.date().to_string();

            *by_day.entry(date).or_insert(0) += 1;
        }

        Ok(())
    })
    .await?;

    Ok(by_day)
}

/// A zone or date error as the framework's error type, so a bad zone is a 500 with a reason rather
/// than a panic.
fn jiff_error(error: laravel::time::Error) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}
