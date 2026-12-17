use laravel::prelude::*;

use crate::http::handlers::{listings_page, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/listings", listings_page::show);

    route.fallback(async || laravel::abort(404));
}
