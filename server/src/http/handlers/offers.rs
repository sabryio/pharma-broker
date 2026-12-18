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
    let mut conditions: Vec<String> = Vec::new();
    let mut binds: Vec<String> = Vec::new();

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

        conditions.push("status = ?".to_owned());
        binds.push(stored);
    }

    // One message's posts, which is what the raw-messages screen asks for when it opens one.
    match query.message_id() {
        // A value that is not a number is the caller's mistake, not a filter that quietly narrows
        // nothing: 422 rather than every message's posts under a heading that says one message.
        None => laravel::abort!(422),
        Some(Some(message_id)) => {
            conditions.push("message_id = ?".to_owned());
            binds.push(message_id.to_string());
        }
        Some(None) => {}
    }

    let filter = if conditions.is_empty() {
        None
    } else {
        Some(conditions.join(" and "))
    };

    let page = page::<Offer>(
        "offers",
        filter.as_deref(),
        binds,
        page_size(query.per_page) as i64,
        laravel::pagination::current_page().max(1) as i64,
    )
    .await?;

    // Where this post was advertised, read from the messages that carry it rather than stored on the
    // post: the same text arriving from three groups is one post seen in three places.
    let ids: Vec<i64> = page.data.iter().map(|row| row.id).collect();
    let groups = crate::http::paged::groups_for("offers", &ids).await?;
    let stated = crate::http::terms::terms_for("offers", &ids).await?;

    let mut answer = serde_json::to_value(page).unwrap_or_default();

    if let Some(rows) = answer.get_mut("data").and_then(|data| data.as_array_mut()) {
        for (index, row) in rows.iter_mut().enumerate() {
            let seen = ids
                .get(index)
                .and_then(|id| groups.get(id))
                .cloned()
                .unwrap_or_default();

            if let Some(object) = row.as_object_mut() {
                object.insert("groups".to_owned(), serde_json::json!(seen));
                // What the post stated, from its reading. Written on every row, present or not, so
                // the screen reads one shape and a missing field is never a guess.
                stated.get(&ids[index]).cloned().unwrap_or_default().insert_into(object);
            }
        }
    }

    Ok(Json(answer))
}
