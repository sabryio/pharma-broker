use laravel::prelude::*;

use crate::models::Request;

pub async fn index() -> laravel::Result<Json<Vec<Request>>> {
    let requests = Request::query()
        .order_by(Request::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(requests))
}
