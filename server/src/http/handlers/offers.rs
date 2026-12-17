use laravel::prelude::*;

use crate::models::Offer;

pub async fn index() -> laravel::Result<Json<Vec<Offer>>> {
    let offers = Offer::query()
        .order_by(Offer::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(offers))
}
