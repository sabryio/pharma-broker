use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;

use crate::http::partial::Partial;
use serde::Serialize;
use serde_json::json;

use crate::http::pages::{last_page, page_size};
use std::collections::HashMap;

use crate::models::{
    MasterMedication, Match, MatchStatus, MatchWeight, MedicationAlias, Offer, OfferStatus, Request, RequestStatus,
};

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

    // Read one row at a time, so a single value the decoder refuses costs that row and not the page.
    // The ids that could not be read go back with the answer: a list that quietly returns nine of ten
    // is the same lie as one that returns none.
    let offer_ids: Vec<i64> = matches.iter().map(|matched| matched.offer_id).collect();
    let request_ids: Vec<i64> = matches.iter().map(|matched| matched.request_id).collect();

    let offers = if offer_ids.is_empty() {
        Partial {
            rows: Vec::new(),
            failed: Vec::new(),
        }
    } else {
        crate::http::partial::read::<Offer>(
            format!("select * from offers where id in ({})", placeholders(offer_ids.len())),
            offer_ids.clone(),
        )
        .await?
    };

    let requests = if request_ids.is_empty() {
        Partial {
            rows: Vec::new(),
            failed: Vec::new(),
        }
    } else {
        crate::http::partial::read::<Request>(
            format!(
                "select * from requests where id in ({})",
                placeholders(request_ids.len())
            ),
            request_ids.clone(),
        )
        .await?
    };

    let unreadable: Vec<i64> = offers.failed.iter().chain(requests.failed.iter()).copied().collect();

    let rows: Vec<MatchRow> = matches
        .into_iter()
        .map(|matched| MatchRow {
            offer: offers.rows.iter().find(|offer| offer.id == matched.offer_id).cloned(),
            request: requests
                .rows
                .iter()
                .find(|request| request.id == matched.request_id)
                .cloned(),
            matched,
        })
        .collect();

    Ok(Json(json!({
        "data": rows,
        // Rows this list could not read, by id. Empty is the normal answer; a number here means the
        // page must say so rather than pretend the list is complete.
        "unreadable": unreadable,
        "total": total,
        "per_page": per_page,
        "current_page": current_page,
        "last_page": last_page(total, per_page),
    })))
}

/// The medication a name stands for, as the shop has curated it: its own names and every spelling
/// attached to them. Loaded once per run, because a run scores every offer against every request.
#[derive(Default)]
struct Resolver {
    by_name: HashMap<String, i64>,
    by_alias: HashMap<String, i64>,
}

impl Resolver {
    async fn load() -> laravel::Result<Self> {
        let masters = MasterMedication::query().get().await?;
        let aliases = MedicationAlias::query().get().await?;

        let mut resolver = Resolver::default();

        for master in masters {
            resolver.by_name.insert(normalise(&master.name), master.id);
        }

        for alias in aliases {
            resolver
                .by_alias
                .insert(normalise(&alias.alias), alias.master_medication_id);
        }

        Ok(resolver)
    }

    /// The master a name names, or nothing when the shop has not curated it. A name that is not
    /// curated is not a guess: it simply has no medication behind it yet.
    fn resolve(&self, name: &str) -> Option<i64> {
        let key = normalise(name);

        self.by_name.get(&key).or_else(|| self.by_alias.get(&key)).copied()
    }
}

/// How much each factor can add to a score, read from the table rather than written here, so a
/// weight is changed in one place and the matcher follows.
struct Weights {
    same_medication: i64,
    price_within_target: i64,
}

impl Weights {
    async fn load() -> laravel::Result<Self> {
        let rows = MatchWeight::query().get().await?;
        let of = |factor: &str| {
            rows.iter()
                .find(|row| row.factor == factor)
                .map(|row| row.weight)
                .unwrap_or(0)
        };

        Ok(Weights {
            same_medication: of("same_medication"),
            price_within_target: of("price_within_target"),
        })
    }
}

/// A name as it is compared: trimmed and case-folded, so "اوجمنتين " and "اوجمنتين" are one string.
fn normalise(name: &str) -> String {
    name.trim().to_lowercase()
}

/// A price as a number, or nothing when the post did not name one. The column is a decimal, so this
/// converts rather than parses.
fn price(value: &Option<laravel::numeric::Decimal>) -> Option<f64> {
    value
        .as_ref()
        .and_then(|amount| amount.to_string().trim().parse::<f64>().ok())
}

/// What the two sides are worth together, or nothing when they are not the same medication.
///
/// This is the matcher's only rule, in one place: a name resolves to its master through the curated
/// names and spellings, and two sides pair when they land on the same master. A side whose name is
/// not curated falls back to comparing the names as strings - an uncurated shop can still match a
/// post to itself, and nothing is guessed about what it might have meant.
fn score(offer: &Offer, request: &Request, resolver: &Resolver, weights: &Weights) -> Option<u8> {
    let offer_master = resolver.resolve(&offer.medication_name);
    let request_master = resolver.resolve(&request.medication_name);

    let same = match (offer_master, request_master) {
        (Some(left), Some(right)) => left == right,
        _ => normalise(&offer.medication_name) == normalise(&request.medication_name),
    };

    if !same {
        return None;
    }

    let mut total = weights.same_medication;

    if let (Some(asked), Some(willing)) = (price(&offer.price), price(&request.target_price))
        && asked <= willing
    {
        total += weights.price_within_target;
    }

    Some(total.clamp(0, 100) as u8)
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
    let resolver = Resolver::load().await?;
    let weights = Weights::load().await?;

    let mut added = 0;

    for offer in &offers {
        for request in &requests {
            let Some(score) = score(offer, request, &resolver, &weights) else {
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
                notes: Some(
                    match (
                        resolver.resolve(&offer.medication_name),
                        resolver.resolve(&request.medication_name)
                    ) {
                        (Some(_), Some(_)) => "same medication, through its curated spellings".to_owned(),
                        _ => "same medication name, not yet curated".to_owned(),
                    }
                ),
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
///
/// The decision is recorded in the audit trail with the person who made it, because a confirmation
/// nobody can attribute later is the thing supervision exists to prevent.
pub async fn review(
    user: Authenticated<crate::models::User>,
    matched: Match,
    Valid(form): Valid<ReviewForm>,
) -> laravel::Result<Json<serde_json::Value>> {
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
            "update matches set status = ?, notes = ?, reviewed_at = ? where id = ?",
        ));

        query = query.bind(status.to_owned());

        query = match notes.clone() {
            Some(text) => query.bind(text),
            None => query.bind(Option::<String>::None),
        };

        // The app's clock with its zone, not `current_timestamp`: a zone-less text is read as local
        // time by the browser, so the review would show two hours early in Cairo.
        query.bind(laravel::now().timestamp()).bind(id).statement().await?;

        Ok(())
    })
    .await?;

    let reviewed = Match::find_or_fail(id).await?;

    crate::audit::record(
        Some(user.id as i64),
        &format!("match.{}", status),
        "match",
        id,
        notes.clone(),
    )
    .await;

    Ok(Json(json!({
        "id": reviewed.id,
        "status": reviewed.status,
        "notes": reviewed.notes,
        "reviewed_at": reviewed.reviewed_at,
    })))
}

/// `?, ?, ?` for an `in (...)` list. SQLite binds one value at a time, so the placeholders are built
/// rather than interpolated: an id is never pasted into SQL as text.
fn placeholders(count: usize) -> String {
    std::iter::repeat_n("?", count).collect::<Vec<_>>().join(", ")
}
