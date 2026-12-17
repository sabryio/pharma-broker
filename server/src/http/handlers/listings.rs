use laravel::prelude::*;

use crate::models::Listing;

pub async fn index() -> laravel::Result<Json<Vec<Listing>>> {
    let listings = Listing::query()
        .order_by(Listing::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(listings))
}
