use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::paged::page;
use crate::http::partial::{Partial, placeholders};
use serde::Serialize;
use serde_json::json;

use crate::http::pages::page_size;

use laravel::model::create;

use crate::models::{Match, MatchStatus, Message, Offer, OfferStatus, Request, RequestStatus};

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
///
/// Read row by row twice: the pairings, and then each side they name. Decoding a page as a set is what
/// turned one unreadable value into an empty screen, and a pairing whose offer cannot be read used to
/// arrive with no offer and no word about it, which reads on the page as "the offer is gone".
pub async fn index(Query(query): Query<MatchFilter>) -> laravel::Result<Json<serde_json::Value>> {
    let status = match query.status.as_str() {
        "pending" => Some(MatchStatus::Pending),
        "confirmed" => Some(MatchStatus::Confirmed),
        "rejected" => Some(MatchStatus::Rejected),
        "all" | "" => None,
        _ => laravel::abort!(422),
    };

    let mut filter = None;
    let mut binds = Vec::new();

    if let Some(status) = status {
        // The stored spelling, which is the enum's own snake_case name: the column holds what serde
        // wrote, and a hand-typed string here would drift from it.
        let stored = serde_json::to_value(status)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default();

        filter = Some("status = ?".to_owned());
        binds.push(stored);
    }

    let page = page::<Match>(
        "matches",
        filter.as_deref(),
        binds,
        page_size(query.per_page) as i64,
        laravel::pagination::current_page().max(1) as i64,
    )
    .await?;

    let unreadable_pairings = page.unreadable;
    let matches = page.data;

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
            offer_ids,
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
            request_ids,
        )
        .await?
    };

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
        // Pairings this list could not read, by id. Empty is the normal answer; a number here means
        // the page must say so rather than pretend the list is complete.
        "unreadable": unreadable_pairings,
        // A pairing whose offer or request could not be read is still shown, with that side absent.
        // These are the ids, so the page can say which side is missing instead of calling it gone.
        "sides_unreadable": { "offers": offers.failed, "requests": requests.failed },
        "total": page.total,
        "per_page": page.per_page,
        "current_page": page.current_page,
        "last_page": page.last_page,
    })))
}

/// How many open posts one call may carry. The cap bounds a call, not the coverage: every open post
/// of the opposite kind is offered, in batches, so an old post does not fall out of reach because
/// newer ones arrived.
const CANDIDATES_PER_CALL: usize = 25;

/// Pair the open posts the model says belong together.
///
/// Rust fetches the candidates, hands them over in batches, and stores what comes back. It does not
/// rank them, filter them by name, or second-guess a `[]`: the model says none when it is not sure.
pub async fn run(
    parser: laravel::config::Section<crate::config::AiParser>,
) -> laravel::Result<Json<serde_json::Value>> {
    // Read row by row, the way the pages do: one value the decoder refuses costs that row and not the
    // run. Decoding these as sets is what made a single unreadable id answer one error and pair
    // nothing at all. Filtering the open posts in Rust rather than in SQL is the same work the run did
    // before - it loaded both tables whole either way - and `partial::read` binds ids only.
    let offers = crate::http::partial::read::<Offer>("select * from offers".to_owned(), Vec::new()).await?;
    let requests =
        crate::http::partial::read::<Request>("select * from requests order by id desc".to_owned(), Vec::new()).await?;
    let existing = crate::http::partial::read::<Match>("select * from matches".to_owned(), Vec::new()).await?;
    let messages = crate::http::partial::read::<Message>("select * from messages".to_owned(), Vec::new()).await?;

    let offers_skipped = offers.failed.len();
    let requests_skipped = requests.failed.len();
    let pairings_skipped = existing.failed.len();
    let messages_skipped = messages.failed.len();

    let offers: Vec<Offer> = offers
        .rows
        .into_iter()
        .filter(|offer| offer.status == OfferStatus::Active)
        .collect();
    let requests: Vec<Request> = requests
        .rows
        .into_iter()
        .filter(|request| request.status == RequestStatus::Active)
        .collect();
    let existing = existing.rows;

    // A post whose row could not be read is not paired and not guessed at: its pairings are simply
    // absent, and the counts below say so where the run's outcome is read.
    let skipped = json!({
        "offers": offers_skipped,
        "requests": requests_skipped,
        "pairings": pairings_skipped,
        "messages": messages_skipped,
    });

    // The posts themselves, so the model reads what was said rather than a name the reader stored.
    let bodies: std::collections::HashMap<i64, String> = messages
        .rows
        .into_iter()
        .map(|message| (message.id, message.body.unwrap_or_default()))
        .collect();

    // One spelling, one medication: the curated names and the spellings a shop attached to them, read
    // once for the whole run. A post written "اوجمنتين" and a master curated as "Augmentin" are the
    // same medication, and the model is told that rather than being asked to know it.
    let canonical = crate::services::aliases::canonical_names().await?;

    let mut added = 0;
    let mut considered = 0;
    // Pairs the shop's own dictionary ruled out before the model ever saw them, and why. A refusal
    // that is not said out loud is a pair silently missing, which is the thing this count exists to
    // prevent; the reasons travel with it so the screen can name the two medications.
    let mut refused = 0;
    let mut refusals: Vec<serde_json::Value> = Vec::new();
    // The reasons are capped rather than unbounded: a run over a large table could refuse hundreds of
    // pairs, and a screen cannot read them anyway. The count stays exact.
    const REFUSALS_KEPT: usize = 50;
    // A pairing the table already holds, found because the insert was refused rather than because the
    // run remembered the table. Its own number, because "already paired" is a fact about the data and
    // "skipped" is a fact about the decoder, and one number for both says nothing.
    let mut already = 0;
    // A call that could not be made is not the model declining. Counting them keeps the two apart on
    // the screen: "paired none" and "could not ask" are different problems for whoever is watching.
    let mut failed = 0;

    for offer in &offers {
        let open: Vec<&Request> = requests
            .iter()
            .filter(|request| {
                if existing
                    .iter()
                    .any(|matched| matched.offer_id == offer.id && matched.request_id == request.id)
                {
                    return false;
                }

                // Refused before the model is asked, not after: a pair the shop's dictionary has
                // already ruled out is never offered, so there is nothing to post-process and nothing
                // for the model to overrule.
                if let Some((left, right)) = crate::services::aliases::different_masters(
                    &canonical,
                    &offer.medication_name,
                    &request.medication_name,
                ) {
                    refused += 1;

                    if refusals.len() < REFUSALS_KEPT {
                        refusals.push(serde_json::json!({
                            "offer_id": offer.id,
                            "request_id": request.id,
                            "reason": format!(
                                "{left} and {right} are two different medications in the shop's own dictionary, so this pair was never offered to the model"
                            ),
                        }));
                    }

                    return false;
                }

                true
            })
            .collect();

        considered += open.len();

        for batch in open.chunks(CANDIDATES_PER_CALL) {
            let candidates: Vec<crate::services::match_parser::Candidate> = batch
                .iter()
                .map(|request| crate::services::match_parser::Candidate {
                    post_id: request.id,
                    medication_name: crate::services::aliases::resolve(&canonical, &request.medication_name),
                    concentration: request.concentration.clone(),
                    text: bodies.get(&request.message_id).cloned().unwrap_or_default(),
                })
                .collect();

            let Ok(answer) = crate::services::match_parser::choose(
                bodies.get(&offer.message_id).map(String::as_str).unwrap_or_default(),
                &crate::services::aliases::resolve(&canonical, &offer.medication_name),
                &candidates,
                &parser,
            )
            .await
            else {
                failed += 1;
                continue;
            };

            for suggestion in answer.suggestions.iter() {
                if existing
                    .iter()
                    .any(|matched| matched.offer_id == offer.id && matched.request_id == suggestion.post_id)
                {
                    continue;
                }

                // The unique index on (offer_id, request_id) is the authority on whether this pair
                // already exists - the table above cannot answer it when a pairing failed to decode,
                // and it never could answer a second worker. Losing that race is not a failure to
                // report: the pairing is there, which is what the run wanted. Anything else is real
                // and goes back to the caller.
                // The pairing carries the question and the answer that produced it, so a reviewer can
                // read why this pair was made instead of taking a number's word for it.
                match create!(Match {
                    offer_id: offer.id,
                    request_id: suggestion.post_id,
                    reason: Some(suggestion.reason.clone()),
                    asked: Some(answer.asked.clone()),
                    answer: Some(answer.answer.clone()),
                    model: Some(answer.model.clone()),
                    prompt_version: Some(answer.prompt_version.to_owned()),
                })
                .await
                {
                    Ok(_) => added += 1,
                    Err(error) => {
                        let paired = Match::query()
                            .filter(Match::offer_id.eq(offer.id))
                            .filter(Match::request_id.eq(suggestion.post_id))
                            .exists()
                            .await?;

                        if !paired {
                            return Err(error);
                        }

                        already += 1;
                    }
                }
            }
        }
    }

    Ok(Json(json!({
        "added": added,
        "considered": considered,
        "already": already,
        "failed": failed,
        // What the decoder refused, by table. Empty is the normal answer; a number here means the run
        // paired less than the open posts and the screen must say so rather than read as complete.
        "skipped": skipped,
        // Pairs the curated dictionary ruled out before the model was asked, with the two medication
        // names each time, so a reviewer can see why a candidate never appeared.
        "refused": refused,
        "refusals": refusals,
    })))
}

/// What a reviewer sends: the new status, a note when they wrote one, and the price that was agreed
/// with the person the pharmacist actually spoke to. The price is theirs to type - no message carries
/// it - so it is written by the same call that records the decision, and an empty box means nothing
/// was agreed yet.
#[laravel::input]
#[validate(anyone)]
pub struct ReviewForm {
    #[validate(required)]
    pub status: String,
    pub notes: Option<String>,
    pub agreed_price: Option<String>,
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

    let agreed = match form.agreed_price.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(text) => match text.parse::<laravel::numeric::Decimal>() {
            Ok(amount) => Some(amount),
            Err(_) => laravel::abort!(422),
        },
    };

    laravel::db::transaction(async |tx| {
        let mut query = tx.query(laravel::db::AssertSqlSafe(
            "update matches set status = ?, notes = ?, agreed_price = ?, reviewed_at = ? where id = ?",
        ));

        query = query.bind(status.to_owned());

        query = match notes.clone() {
            Some(text) => query.bind(text),
            None => query.bind(Option::<String>::None),
        };

        query = match agreed.clone() {
            Some(amount) => query.bind(amount),
            None => query.bind(Option::<laravel::numeric::Decimal>::None),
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
        "agreed_price": reviewed.agreed_price.map(|amount| amount.to_string()),
        "reviewed_at": reviewed.reviewed_at,
    })))
}
