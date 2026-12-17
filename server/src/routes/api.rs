use laravel::prelude::*;

use crate::http::handlers::{
    ai_health, curation, matches, messages, offers, people, priority_medications, requests, weights,
};

/// Which framework build this is, so a deploy can be identified from outside.
pub async fn version() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "laravel": laravel::VERSION }))
}

pub fn routes(route: &mut Router) {
    route.get("/version", version);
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
    route.get("/medications", curation::masters);
    route.post("/medications", curation::store_master);
    route.patch("/medications/{master_medication}", curation::rename_master);
    route.get("/medications/{master_medication}/aliases", curation::aliases);
    route.post("/medications/aliases", curation::store_alias);
    route.get("/weights", weights::index);
    route.patch("/weights/{match_weight}", weights::update);
    route.get("/priority-medications", priority_medications::index);
    route.post("/priority-medications", priority_medications::store);
    route.delete(
        "/priority-medications/{priority_medication}",
        priority_medications::destroy,
    );
    route.get("/participants", people::participants);
    route.get("/groups", people::chats);
    route.get("/offers", offers::index);
    route.get("/requests", requests::index);
}
