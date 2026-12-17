use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::http::pages::{last_page, page_size};
use crate::models::{Match, MatchStatus, Offer, OfferStatus, Request, RequestStatus};

/// A match as the page shows it: the two sides, so the reviewer sees what is being paired without a
/// second round trip.
#[derive(Serialize)]
pub struct MatchRow {
    #[serde(flatten)]
    matched: Match,
    offer: Option<Offer>,
    request: Option<Request>,
}

/// What the matches list can be narrowed by. `all` does not narrow anything, which is what the
/// page asks for when nobody has picked a status.
#[laravel::query]
pub struct MatchFilter {
    #[default = 20]
    pub per_page: u64,
    #[default]
    pub status: String,
}

/// The matches, newest first, each with both sides.
pub async fn index(Query(query): Query<MatchFilter>) -> laravel::Result<Json<serde_json::Value>> {
    let status = match query.status.as_str() {
        "pending" => Some(MatchStatus::Pending),
        "confirmed" => Some(MatchStatus::Confirmed),
        "rejected" => Some(MatchStatus::Rejected),
        "all" | "" => None,
        _ => laravel::abort!(422),
    };

    let mut listing = Match::query().order_by(Match::id.desc());

    if let Some(status) = status {
        listing = listing.filter(Match::status.eq(status));
    }

    let page = listing.paginate(page_size(query.per_page)).await?;

    let (total, per_page, current_page) = (page.total(), page.per_page(), page.current_page());
    let matches = page.into_items();

    let offers = if matches.is_empty() {
        Vec::new()
    } else {
        Offer::query()
            .filter(laravel::db::any(
                matches.iter().map(|matched| Offer::id.eq(matched.offer_id)),
            ))
            .get()
            .await?
    };
    let requests = if matches.is_empty() {
        Vec::new()
    } else {
        Request::query()
            .filter(laravel::db::any(
                matches.iter().map(|matched| Request::id.eq(matched.request_id)),
            ))
            .get()
            .await?
    };

    let rows: Vec<MatchRow> = matches
        .into_iter()
        .map(|matched| MatchRow {
            offer: offers.iter().find(|offer| offer.id == matched.offer_id).cloned(),
            request: requests
                .iter()
                .find(|request| request.id == matched.request_id)
                .cloned(),
            matched,
        })
        .collect();

    Ok(Json(json!({
        "data": rows,
        "total": total,
        "per_page": per_page,
        "current_page": current_page,
        "last_page": last_page(total, per_page),
    })))
}

/// What the matcher knows how to say today: the two sides name the same medication.
///
/// One rule, in one place. The score is 100 for that and there is nothing else yet - the weights
/// module replaces this function rather than being bolted beside it.
fn score(offer: &Offer, request: &Request) -> Option<u8> {
    let same = offer
        .medication_name
        .trim()
        .eq_ignore_ascii_case(request.medication_name.trim());

    if same { Some(100) } else { None }
}

/// Pair every active offer with every active request for the same medication, once.
///
/// Answers how many pairs it added: a second run adds nothing, because a pair that already exists is
/// not a new match. That is the property the test pins.
pub async fn run() -> laravel::Result<Json<serde_json::Value>> {
    let offers = Offer::query()
        .filter(Offer::status.eq(OfferStatus::Active))
        .get()
        .await?;
    let requests = Request::query()
        .filter(Request::status.eq(RequestStatus::Active))
        .get()
        .await?;
    let existing = Match::query().get().await?;

    let mut added = 0;

    for offer in &offers {
        for request in &requests {
            let Some(score) = score(offer, request) else {
                continue;
            };

            let already = existing
                .iter()
                .any(|matched| matched.offer_id == offer.id && matched.request_id == request.id);

            if already {
                continue;
            }

            create!(Match {
                offer_id: offer.id,
                request_id: request.id,
                score,
                notes: Some("same medication name".to_owned()),
            })
            .await?;

            added += 1;
        }
    }

    Ok(Json(json!({ "added": added })))
}

/// What a reviewer sends: the new status and, when they wrote one, a note.
#[laravel::input]
#[validate(anyone)]
pub struct ReviewForm {
    #[validate(required)]
    pub status: String,
    pub notes: Option<String>,
}

/// Confirm or reject a match. `reviewed_at` is the database's own clock rather than ours, so the row
/// carries the time of the write and not the time of a value we happened to hold.
pub async fn review(matched: Match, Valid(form): Valid<ReviewForm>) -> laravel::Result<Json<serde_json::Value>> {
    let status = match form.status.as_str() {
        "confirmed" => "confirmed",
        "rejected" => "rejected",
        "pending" => "pending",
        _ => laravel::abort!(422),
    };

    let id = matched.id;
    let notes = form.notes.clone();

    laravel::db::transaction(async |tx| {
        let mut query = tx.query(laravel::db::AssertSqlSafe(
            "update matches set status = ?, notes = ?, reviewed_at = current_timestamp where id = ?",
        ));

        query = query.bind(status.to_owned());

        query = match notes.clone() {
            Some(text) => query.bind(text),
            None => query.bind(Option::<String>::None),
        };

        query.bind(id).statement().await?;

        Ok(())
    })
    .await?;

    let reviewed = Match::find_or_fail(id).await?;

    Ok(Json(json!({
        "id": reviewed.id,
        "status": reviewed.status,
        "notes": reviewed.notes,
        "reviewed_at": reviewed.reviewed_at,
    })))
}
