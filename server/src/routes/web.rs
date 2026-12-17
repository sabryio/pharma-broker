use laravel::prelude::*;

use laravel::auth::Authenticate;

use crate::http::handlers::{listings_page, media, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/listings", listings_page::show);
    route.get("/media/messages/{message}", media::show).middleware(Authenticate);

    route.fallback(async || laravel::abort(404));
}
