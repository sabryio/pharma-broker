use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Offer, Request};

pub async fn show() -> laravel::Result<Page> {
    let offers = Offer::query()
        .order_by(Offer::id.desc())
        .limit(50)
        .get()
        .await?;

    let requests = Request::query()
        .order_by(Request::id.desc())
        .limit(50)
        .get()
        .await?;

    let api_url = std::env::var("APP_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".to_owned());

    Ok(inertia::render(
        "Listings/Index",
        props! { offers, requests, apiUrl => api_url },
    ))
}
