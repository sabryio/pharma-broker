use laravel::prelude::*;

use crate::http::handlers::{listings, messages};

pub fn routes(route: &mut Router) {
    route.get("/listings", listings::index);
    route.get("/messages", messages::index);
}
