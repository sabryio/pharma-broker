use laravel::prelude::*;

use laravel::auth::Authenticate;

use crate::http::handlers::{auth, health, media, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    // Unauthenticated on purpose: a container healthcheck has no session, and a probe that cannot
    // sign in cannot tell a ready server from an unready one.
    route.get("/health", health::show);
    route.get("/login", auth::show);
    route.post("/login", auth::login);
    route.post("/logout", auth::logout);

    route
        .get("/media/messages/{message}", media::show)
        .middleware(Authenticate);

    route.fallback(async || laravel::abort(404));
}
