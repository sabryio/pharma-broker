use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::http::pages::{PageQuery, page_size};
use crate::models::Request;

pub async fn index(Query(query): Query<PageQuery>) -> laravel::Result<Json<Paginator<Request>>> {
    let requests = Request::query()
        .order_by(Request::id.desc())
        .paginate(page_size(query.per_page))
        .await?;

    Ok(Json(requests))
}
