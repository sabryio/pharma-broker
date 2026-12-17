//! Moving a post from one side of the market to the other.
//!
//! A shop writes "مطلوب" where it meant "متوفر", or the reader hears a request in an offer. The row
//! has to move, and the move has to be explainable afterwards: who did it, which row, which way, and
//! what it cost. A reclassification deletes the pairings that were made on the wrong side - they were
//! pairs of a thing that is not what it claimed - so the count of them goes into the record too.

use laravel::db::AssertSqlSafe;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Offer, OfferStatus, Request, RequestStatus, User};

/// What a move answers: the row on its new side, and what the move removed.
fn moved(kind: &str, id: i64, matches_removed: i64) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "moved": true,
        "kind": kind,
        "id": id,
        "matches_removed": matches_removed,
    }))
}

/// Turn an offer into a request: the same post, on the other side of the market.
///
/// The actor comes from the session, never from the body: the client says which row and which way,
/// and nothing about who is asking. A field the client could set would be a name anybody could type.
pub async fn offer_to_request(user: Authenticated<User>, offer: Offer) -> laravel::Result<Json<serde_json::Value>> {
    let id = offer.id;

    let moved_into = create!(Request {
        message_id: offer.message_id,
        medication_name: &offer.medication_name,
        quantity: offer.quantity.clone(),
        // The price was what the shop asked for it; as a request it becomes what they will pay.
        target_price: offer.price.clone(),
        status: RequestStatus::Active,
        reading_id: offer.reading_id,
        confidence: offer.confidence,
    })
    .await?;

    let removed = matches_for(Some(id), None).await?;

    offer.delete().await?;

    crate::audit::record(
        Some(user.id as i64),
        "offer.reclassified",
        "offer",
        id,
        Some(format!(
            "moved to request #{}, {} pairing(s) removed",
            moved_into.id, removed
        )),
    )
    .await;

    Ok(moved("request", moved_into.id, removed))
}

/// Turn a request into an offer.
pub async fn request_to_offer(user: Authenticated<User>, request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let id = request.id;

    let moved_into = create!(Offer {
        message_id: request.message_id,
        medication_name: &request.medication_name,
        quantity: request.quantity.clone(),
        price: request.target_price.clone(),
        expiry: None,
        status: OfferStatus::Active,
        reading_id: request.reading_id,
        confidence: request.confidence,
    })
    .await?;

    let removed = matches_for(None, Some(id)).await?;

    request.delete().await?;

    crate::audit::record(
        Some(user.id as i64),
        "request.reclassified",
        "request",
        id,
        Some(format!(
            "moved to offer #{}, {} pairing(s) removed",
            moved_into.id, removed
        )),
    )
    .await;

    Ok(moved("offer", moved_into.id, removed))
}

/// Delete the pairings made on the side being moved, and answer how many there were.
///
/// They are removed rather than carried across: a pairing was a claim about an offer and a request,
/// and one of the two has just stopped being what it was. A match that survived the move would be a
/// pairing of a row that no longer exists with a row it never actually met.
async fn matches_for(offer_id: Option<i64>, request_id: Option<i64>) -> laravel::Result<i64> {
    let (column, id) = match (offer_id, request_id) {
        (Some(id), _) => ("offer_id", id),
        (None, Some(id)) => ("request_id", id),
        _ => return Ok(0),
    };

    laravel::db::transaction(async |tx| {
        // Counted before the delete, in the same transaction: a count taken afterwards is always
        // zero, and the number is the whole point of recording the move.
        let rows = tx
            .query(AssertSqlSafe(format!(
                "select count(*) as total from matches where {column} = ?"
            )))
            .bind(id)
            .select()
            .await?;

        let total: i64 = rows
            .first()
            .map(|row| row.try_get::<i64>("total"))
            .transpose()?
            .unwrap_or(0);

        tx.query(AssertSqlSafe(format!("delete from matches where {column} = ?")))
            .bind(id)
            .statement()
            .await?;

        Ok(total)
    })
    .await
}
