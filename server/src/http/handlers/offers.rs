use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::http::pages::{ListQuery, page_size};
use crate::models::{Offer, OfferStatus};

/// The offers, newest first, narrowed by status when the page asks for one.
pub async fn index(Query(query): Query<ListQuery>) -> laravel::Result<Json<Paginator<Offer>>> {
    let mut listing = Offer::query().order_by(Offer::id.desc());

    if let Some(status) = query.status()? {
        let status = match status {
            "active" => OfferStatus::Active,
            "matched" => OfferStatus::Matched,
            "expired" => OfferStatus::Expired,
            "withdrawn" => OfferStatus::Withdrawn,
            _ => laravel::abort!(422),
        };

        listing = listing.filter(Offer::status.eq(status));
    }

    Ok(Json(listing.paginate(page_size(query.per_page)).await?))
}
