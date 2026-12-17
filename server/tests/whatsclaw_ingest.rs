use hmac::{Hmac, Mac};
use laravel::Application;

use app::models::User;

/// A signed-in person: the /api routes answer 401 without one. The webhook does not need one - it
/// carries its own signature.
async fn signed_in() -> User {
    User::factory().create().await.unwrap()
}
use laravel::testing::prelude::*;
use sha2::Sha256;

const SECRET: &str = "test-secret";

const TIMESTAMP: &str = "1765000000";

fn signature(secret: &str, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{TIMESTAMP}.{body}").as_bytes());

    format!("v1={}", hex::encode(mac.finalize().into_bytes()))
}

fn delivery(id: &str, text: &str) -> String {
    json!({
        "id": "delivery-1",
        "type": "message.received",
        "created_at": "2026-12-17T11:28:00Z",
        "session_id": "sess_1",
        "data": { "message": {
            "id": id,
            "provider_message_id": "wamid.provider",
            "direction": "inbound",
            "peer": "120363000000000000@g.us",
            "chat": "group",
            "group_name": "صيدليات الجيزة",
            "sender": "201000000000@s.whatsapp.net",
            "sender_number": "201000000000",
            "sender_jid": "201000000000@s.whatsapp.net",
            "kind": "text",
            "state": null,
            "body": text,
            "created_at": "2026-12-17T11:27:59Z"
        } }
    })
    .to_string()
}

/// Wait for the follow-up work the receiver queues after its answer. The receiver deliberately
/// does not wait for it, so a test cannot assert on it the moment the response lands.
async fn wait_for_count(table: &str, expected: u64) {
    for _ in 0..200 {
        let count: u64 = laravel::db::table(table).count().await.unwrap();

        if count == expected {
            return;
        }

        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    let count: u64 = laravel::db::table(table).count().await.unwrap();

    assert_eq!(count, expected, "{table} never reached {expected}");
}

#[laravel::test]
async fn a_signed_delivery_is_stored_and_read_into_an_offer(app: Application) {
    let user = signed_in().await;
    let body = delivery("wamid-1", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", TIMESTAMP)
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-1")
        .body(body)
        .await
        .assert_ok()
        .assert_json(json!({ "status": "accepted" }));

    app.assert_database_has("messages", json!({ "external_id": "wamid-1" }))
        .await;
    wait_for_count("offers", 1).await;
    app.assert_database_has("offers", json!({ "quantity": "20 علبه" }))
        .await;

    // The list says the message has been read, computed from the reading rather than stored.
    // Red if the flag stops being derived: it would come back false for a message with a reading.
    //
    // The Items column is the same kind of figure: counted in SQL from the offers and requests that
    // point at the post. Red if it goes back to being a constant - the column used to print an em
    // dash on every row because nothing ever filled it.
    app.get("/api/messages")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.processed", true)
        .assert_json_path("data.0.offer_count", 1)
        .assert_json_path("data.0.request_count", 0);
}

#[laravel::test]
async fn a_repeated_delivery_is_stored_once(app: Application) {
    let body = delivery("wamid-2", "محتاج كونجستال 20 قرص");
    let signature = signature(SECRET, &body);

    for _ in 0..2 {
        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature.clone())
            .header("x-whatsclaw-timestamp", TIMESTAMP)
            .body(body.clone())
            .await
            .assert_ok();
    }

    // "محتاج" is a request, so the reading lands in requests, once, however many times the same
    // delivery arrives.
    wait_for_count("requests", 1).await;

    let messages: u64 = laravel::db::table("messages").count().await.unwrap();
    let requests: u64 = laravel::db::table("requests").count().await.unwrap();

    assert_eq!(messages, 1);
    assert_eq!(requests, 1);
}

#[laravel::test]
async fn a_delivery_with_a_wrong_signature_is_refused(app: Application) {
    let body = delivery("wamid-3", "متوفر بروفين 20 علبه");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature("not-the-secret", &body))
        .header("x-whatsclaw-timestamp", TIMESTAMP)
        .body(body)
        .await
        .assert_unauthorized();

    let messages: u64 = laravel::db::table("messages").count().await.unwrap();

    assert_eq!(messages, 0);
}

#[laravel::test]
async fn a_message_that_is_not_a_listing_is_stored_without_one(app: Application) {
    let body = delivery("wamid-4", "ازيك يا دكتور عامل ايه");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", TIMESTAMP)
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-1")
        .body(body)
        .await
        .assert_ok();

    app.assert_database_has("messages", json!({ "external_id": "wamid-4" }))
        .await;

    // Give the queued reading time to run, so this is not passing just because nothing has run yet.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    let offers: u64 = laravel::db::table("offers").count().await.unwrap();
    let requests: u64 = laravel::db::table("requests").count().await.unwrap();

    assert_eq!(offers, 0);
    assert_eq!(requests, 0);

    // And the list says so: zero produced items rather than an em dash or a guess.
    let user = signed_in().await;
    app.get("/api/messages")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.offer_count", 0)
        .assert_json_path("data.0.request_count", 0);
}

#[laravel::test]
async fn a_message_behind_an_offer_cannot_be_deleted(app: Application) {
    let user = signed_in().await;
    let body = delivery("wamid-9", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", TIMESTAMP)
        .body(body)
        .await
        .assert_ok();

    wait_for_count("offers", 1).await;

    // Red if the guard goes: the post would be deleted out from under the offer it produced.
    app.delete("/api/messages/1").acting_as(&user).await.assert_status(409);

    let messages: u64 = laravel::db::table("messages").count().await.unwrap();

    assert_eq!(messages, 1);
}

#[laravel::test]
async fn a_message_nothing_depends_on_is_deleted(app: Application) {
    let user = signed_in().await;
    let body = delivery("wamid-10", "ازيك يا دكتور عامل ايه");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", TIMESTAMP)
        .body(body)
        .await
        .assert_ok();

    // Let the queued reading finish, so the delete is not racing it.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    app.delete("/api/messages/1").acting_as(&user).await.assert_ok();

    let messages: u64 = laravel::db::table("messages").count().await.unwrap();

    assert_eq!(messages, 0);
}

#[laravel::test]
async fn the_list_narrows_to_what_was_searched_for(app: Application) {
    let user = signed_in().await;
    for (id, text) in [
        ("wamid-20", "متوفر اوجمنتين 20 علبه AMOX"),
        ("wamid-21", "ازيك يا دكتور CONGESTAL"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", TIMESTAMP)
            .body(body)
            .await
            .assert_ok();
    }

    wait_for_count("messages", 2).await;

    // Red if the search filter is dropped: both rows would come back.
    app.get("/api/messages?search=AMOX")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json(json!({ "total": 1 }));

    app.get("/api/messages")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2);
}

#[laravel::test]
async fn the_list_filters_by_whether_a_message_was_read(app: Application) {
    let user = signed_in().await;
    for (id, text) in [
        ("wamid-30", "متوفر اوجمنتين 20 علبه"),
        ("wamid-31", "محتاج كونجستال 20 قرص"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", TIMESTAMP)
            .body(body)
            .await
            .assert_ok();
    }

    wait_for_count("messages", 2).await;
    wait_for_count("message_readings", 2).await;

    // Leave one message read and one not, so the filter has something to separate: with a single
    // message the assertion could not tell a working filter from a missing one.
    laravel::db::table("message_readings")
        .filter(laravel::db::col("message_id").eq(1))
        .delete()
        .await
        .unwrap();

    // Red if the status filter stops reading the readings: both pages would return both rows.
    app.get("/api/messages?status=processed")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);

    app.get("/api/messages?status=unprocessed")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);

    app.get("/api/messages?status=error")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);

    app.get("/api/messages")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2);
}

#[laravel::test]
async fn the_same_person_in_two_groups_is_one_participant_and_two_chats(app: Application) {
    for (delivery_id, chat, group) in [
        ("wamid-40", "120363000000000001@g.us", "صيدليات الجيزة"),
        ("wamid-41", "120363000000000002@g.us", "صيدليات المهندسين"),
    ] {
        let mut body = serde_json::from_str::<serde_json::Value>(&delivery(delivery_id, "متوفر اوجمنتين")).unwrap();
        body["data"]["message"]["chat"] = json!(chat);
        body["data"]["message"]["peer"] = json!(chat);
        body["data"]["message"]["group_name"] = json!(group);
        let body = body.to_string();

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", TIMESTAMP)
            .body(body)
            .await
            .assert_ok();
    }

    wait_for_count("messages", 2).await;

    // Red if the identity stops being the JID: the same writer would be duplicated, or the two
    // groups would collapse into one chat.
    let participants: u64 = laravel::db::table("participants").count().await.unwrap();
    let chats: u64 = laravel::db::table("chats").count().await.unwrap();

    assert_eq!(participants, 1);
    assert_eq!(chats, 2);

    app.assert_database_has("chats", json!({ "kind": "group", "name": "صيدليات الجيزة" }))
        .await;
}

#[laravel::test]
async fn the_matcher_pairs_each_offer_once_and_carries_both_sides(app: Application) {
    let user = signed_in().await;
    for (id, text) in [
        ("wamid-offer", "متوفر اوجمنتين 20 علبه سعر 95"),
        ("wamid-request", "محتاج اوجمنتين 5 علب"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", TIMESTAMP)
            .body(body)
            .await
            .assert_ok();
    }

    wait_for_count("offers", 1).await;
    wait_for_count("requests", 1).await;

    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 1);

    // Red if the matcher stops skipping a pair it already wrote: the second run would add the same
    // pair again and the queue would grow a duplicate on every push.
    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 0);

    let matches: u64 = laravel::db::table("matches").count().await.unwrap();

    assert_eq!(matches, 1);

    // Red if the list stops carrying the sides: the reviewer would see a score with nothing to judge.
    app.get("/api/matches")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.offer.medication_name", "اوجمنتين")
        .assert_json_path("data.0.request.medication_name", "اوجمنتين")
        // 80 is the stored weight for the same medication; the price factor adds nothing here
        // because the request named no target price.
        .assert_json_path("data.0.score", 80);

    // Red if the status stops being validated or reviewed_at stops coming from the database.
    app.patch("/api/matches/1")
        .acting_as(&user)
        .header("content-type", "application/json")
        .body(json!({ "status": "nonsense" }).to_string())
        .await
        .assert_status(422);

    app.patch("/api/matches/1")
        .acting_as(&user)
        .header("content-type", "application/json")
        .body(json!({ "status": "confirmed", "notes": "متطابق" }).to_string())
        .await
        .assert_ok()
        .assert_json_path("status", "confirmed");

    // Red if the status filter stops being applied: the confirmed match would still be in the queue
    // the reviewer is working through.
    app.get("/api/matches?status=pending")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);

    app.get("/api/matches?status=confirmed")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);

    // Red if the reviewed time goes back to `current_timestamp`: a zone-less text is read as local
    // time by the browser, so a decision made at 18:38 in Cairo would show as 16:38.
    let reviewed_at_text: String = laravel::db::table("matches")
        .filter(laravel::db::col("id").eq(1))
        .value("reviewed_at")
        .await
        .unwrap()
        .expect("reviewed_at");

    assert!(
        reviewed_at_text.ends_with('Z') || reviewed_at_text.contains("+00:00"),
        "reviewed_at carries no zone: {reviewed_at_text}"
    );

    let reviewed_at: Option<String> = laravel::db::table("matches")
        .filter(laravel::db::col("id").eq(1))
        .value("reviewed_at")
        .await
        .unwrap();

    assert!(reviewed_at.is_some(), "reviewed_at was not written");

    // Red if a decision stops being recorded with the person behind it: the audit trail would show
    // the confirmation and not who made it, which is the one thing supervision exists to prevent.
    // The 422 above must leave no row: one decision, one event.
    app.get("/api/audit-events")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.action", "match.confirmed")
        .assert_json_path("data.0.subject_type", "match")
        .assert_json_path("data.0.subject_id", 1)
        .assert_json_path("data.0.detail", "متطابق")
        // The name is joined, not looked up per row: a feed that shows ids is a feed nobody reads.
        // It is the signed-in person's own name, read from the factory rather than assumed.
        .assert_json_path("data.0.actor_name", json!(user.name));

    // Same property for the audit row: the moment it records has to carry its zone, or the feed
    // shows every decision two hours early in Cairo.
    let written_at: String = laravel::db::table("audit_events")
        .value("created_at")
        .await
        .unwrap()
        .expect("created_at");

    assert!(
        written_at.ends_with('Z') || written_at.contains("+00:00"),
        "the audit row carries no zone: {written_at}"
    );
}

#[laravel::test]
async fn the_matcher_resolves_a_spelling_to_its_medication_before_scoring(app: Application) {
    let user = signed_in().await;
    // The shop curates one medication and one spelling of it: posts write "اوجمنتين 1جم", the master
    // is "اوجمنتين".
    let master = app
        .post("/api/medications")
        .acting_as(&user)
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين", "form": "اقراص" }).to_string())
        .await
        .assert_ok()
        .json()["id"]
        .as_i64()
        .unwrap();

    app.post("/api/medications/aliases")
        .acting_as(&user)
        .header("content-type", "application/json")
        .body(json!({ "alias": "اوجمنتين 1جم", "master_medication_id": master }).to_string())
        .await
        .assert_ok();

    for (id, text) in [
        ("wamid-offer-alias", "متوفر اوجمنتين 1جم 20 علبه سعر 95"),
        ("wamid-request-master", "محتاج اوجمنتين 5 علب سعر 100"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", TIMESTAMP)
            .body(body)
            .await
            .assert_ok();
    }

    wait_for_count("offers", 1).await;
    wait_for_count("requests", 1).await;

    // Red if the matcher goes back to comparing names as strings: the two sides are written
    // differently, so nothing would pair. This is the case that makes the curation work count.
    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 1);

    // 80 for the same medication plus 20 because the offer asks 95 for a request that will pay 100.
    app.get("/api/matches")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.score", 100)
        .assert_json_path("data.0.notes", "same medication, through its curated spellings");
}

#[laravel::test]
async fn two_different_curated_medications_never_pair(app: Application) {
    let user = signed_in().await;
    for name in ["اوجمنتين", "لوسك"] {
        app.post("/api/medications")
            .acting_as(&user)
            .header("content-type", "application/json")
            .body(json!({ "name": name }).to_string())
            .await
            .assert_ok();
    }

    for (id, text) in [
        ("wamid-offer-a", "متوفر اوجمنتين 20 علبه سعر 95"),
        ("wamid-request-b", "محتاج لوسك 5 علب سعر 100"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", TIMESTAMP)
            .body(body)
            .await
            .assert_ok();
    }

    wait_for_count("offers", 1).await;
    wait_for_count("requests", 1).await;

    // Red if resolution ever collapses two curated medications into one.
    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 0);
}
