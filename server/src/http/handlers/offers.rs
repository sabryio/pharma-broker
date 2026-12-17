use laravel::prelude::*;

use crate::http::paged::page;
use crate::http::pages::{ListQuery, page_size};
use crate::models::{Offer, OfferStatus};

/// The offers, newest first, narrowed by status when the page asks for one.
///
/// Read row by row rather than as a set: one value the decoder refuses used to fail the whole page,
/// and the shop saw an empty list where it had rows. Now that row is named in `unreadable` and the
/// rest are shown, which is the difference between a list that is short and a list that lies.
pub async fn index(Query(query): Query<ListQuery>) -> laravel::Result<Json<serde_json::Value>> {
    let mut filter = None;
    let mut binds = Vec::new();

    if let Some(status) = query.status()? {
        let status = match status {
            "active" => OfferStatus::Active,
            "matched" => OfferStatus::Matched,
            "expired" => OfferStatus::Expired,
            "withdrawn" => OfferStatus::Withdrawn,
            _ => laravel::abort!(422),
        };

        // The stored spelling, which is the enum's own snake_case name: the column holds what serde
        // wrote, and a hand-typed string here would drift from it.
        let stored = serde_json::to_value(status)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default();

        filter = Some("status = ?".to_owned());
        binds.push(stored);
    }

    let page = page::<Offer>(
        "offers",
        filter.as_deref(),
        binds,
        page_size(query.per_page) as i64,
        laravel::pagination::current_page().max(1) as i64,
    )
    .await?;

    Ok(Json(serde_json::to_value(page).unwrap_or_default()))
}
