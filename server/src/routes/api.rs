use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{
    ai_health, curation, groups, matches, messages, offers, people, priority_medications, reclassify, requests, session,
};

/// Which framework build this is, so a deploy can be identified from outside.
pub async fn version() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "laravel": laravel::VERSION }))
}

/// The API the app calls. It is registered inside the `web` group on purpose: this is one
/// same-origin app whose session cookie is the credential, and the session middleware is what makes
/// `Authenticate` able to answer at all - in the `api` group, which carries no session, the guard can
/// only fail with "this route has no request guard and no session".
pub fn routes(route: &mut Router) {
    route.prefix("/api").middleware(Authenticate).group(|route| {
        route.get("/version", version);
        route.get("/session", session::show);
        route.get("/ai/health", ai_health::show);
        route.get("/messages", messages::index);
        route.post("/messages/text", messages::store);
        route.get("/messages/{message}", messages::show);
        route.delete("/messages/{message}", messages::destroy);
        route.post("/messages/{message}/reparse", messages::reparse);
        route.get("/messages/failed", messages::failed);
        route.post("/messages/bulk/delete", messages::bulk_destroy);
        route.post("/messages/bulk/reparse", messages::bulk_reparse);
        route.get("/matches", matches::index);
        route.post("/matches/run", matches::run);
        route.patch("/matches/{match}", matches::review);
        // Moving a post to the other side of the market. The body carries nothing: the row is in the
        // path and the actor comes from the session.
        route.post("/offers/{offer}/reclassify", reclassify::offer_to_request);
        route.post("/requests/{request}/reclassify", reclassify::request_to_offer);
        route.get("/medications", curation::masters);
        route.post("/medications", curation::store_master);
        route.patch("/medications/{master_medication}", curation::rename_master);
        route.get("/medications/{master_medication}/aliases", curation::aliases);
        route.post("/medications/aliases", curation::store_alias);
        route.get("/priority-medications", priority_medications::index);
        route.post("/priority-medications", priority_medications::store);
        route.delete(
            "/priority-medications/{priority_medication}",
            priority_medications::destroy,
        );
        route.get("/participants", people::participants);
        route.get("/groups", people::chats);
        // Ask the gateway what its groups are called now, and write only the names that changed.
        route.post("/groups/sync", groups::sync);
        route.get("/offers", offers::index);
        route.get("/requests", requests::index);
        route.get("/audit-events", crate::audit::index);
        route.get("/stats", crate::http::handlers::stats::index);
    });
}
