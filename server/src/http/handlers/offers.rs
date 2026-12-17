use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::http::pages::{PageQuery, page_size};
use crate::models::Offer;

pub async fn index(Query(query): Query<PageQuery>) -> laravel::Result<Json<Paginator<Offer>>> {
    let offers = Offer::query()
        .order_by(Offer::id.desc())
        .paginate(page_size(query.per_page))
        .await?;

    Ok(Json(offers))
}
