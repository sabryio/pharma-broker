use laravel::prelude::*;

use crate::http::handlers::{listings, messages, offers, requests};

pub fn routes(route: &mut Router) {
    route.get("/listings", listings::index);
    route.get("/messages", messages::index);
    route.get("/offers", offers::index);
    route.get("/requests", requests::index);
}
