use laravel::prelude::*;

use crate::http::paged::page;
use crate::http::pages::{ListQuery, page_size};
use crate::models::{Request, RequestStatus};

/// The requests, newest first, narrowed by status when the page asks for one.
///
/// Read row by row for the same reason as the offers: one value the decoder refuses used to fail the
/// whole page, and the shop saw an empty list where it had rows.
pub async fn index(Query(query): Query<ListQuery>) -> laravel::Result<Json<serde_json::Value>> {
    let mut filter = None;
    let mut binds = Vec::new();

    if let Some(status) = query.status()? {
        let status = match status {
            "active" => RequestStatus::Active,
            "matched" => RequestStatus::Matched,
            "fulfilled" => RequestStatus::Fulfilled,
            "withdrawn" => RequestStatus::Withdrawn,
            _ => laravel::abort!(422),
        };

        let stored = serde_json::to_value(status)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default();

        filter = Some("status = ?".to_owned());
        binds.push(stored);
    }

    let page = page::<Request>(
        "requests",
        filter.as_deref(),
        binds,
        page_size(query.per_page) as i64,
        laravel::pagination::current_page().max(1) as i64,
    )
    .await?;

    Ok(Json(serde_json::to_value(page).unwrap_or_default()))
}
