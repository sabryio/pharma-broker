use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::http::pages::{ListQuery, page_size};
use crate::models::{Request, RequestStatus};

/// The requests, newest first, narrowed by status when the page asks for one.
pub async fn index(Query(query): Query<ListQuery>) -> laravel::Result<Json<Paginator<Request>>> {
    let mut listing = Request::query().order_by(Request::id.desc());

    if let Some(status) = query.status()? {
        let status = match status {
            "active" => RequestStatus::Active,
            "matched" => RequestStatus::Matched,
            "fulfilled" => RequestStatus::Fulfilled,
            "withdrawn" => RequestStatus::Withdrawn,
            _ => laravel::abort!(422),
        };

        listing = listing.filter(Request::status.eq(status));
    }

    Ok(Json(listing.paginate(page_size(query.per_page)).await?))
}
