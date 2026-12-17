use laravel::prelude::*;

use crate::http::handlers::whatsclaw_webhooks;
use crate::http::middleware::verify_whatsclaw_signature;

pub fn routes(route: &mut Router) {
    route.middleware(verify_whatsclaw_signature).group(|route| {
        route.post("/webhooks/whatsclaw", whatsclaw_webhooks::store);
    });
}
