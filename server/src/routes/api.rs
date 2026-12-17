use laravel::prelude::*;

use crate::http::handlers::{messages, offers, requests};

pub fn routes(route: &mut Router) {
    route.get("/messages", messages::index);
    route.post("/messages/text", messages::store);
    route.get("/offers", offers::index);
    route.get("/requests", requests::index);
}
