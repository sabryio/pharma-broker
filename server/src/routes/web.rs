use laravel::prelude::*;

use laravel::auth::Authenticate;

use crate::http::handlers::{auth, listings_page, media, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/login", auth::show);
    route.post("/login", auth::login);
    route.post("/logout", auth::logout);

    route
        .get("/listings", listings_page::show)
        .middleware(Authenticate);
    route.get("/media/messages/{message}", media::show).middleware(Authenticate);

    route.fallback(async || laravel::abort(404));
}
