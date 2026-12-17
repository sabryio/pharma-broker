use hmac::{Hmac, Mac};
use laravel::testing::prelude::*;
use laravel::Application;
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

#[laravel::test]
async fn a_signed_delivery_is_stored_and_read_into_a_listing(app: Application) {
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
    app.assert_database_has(
        "listings",
        json!({ "kind": "offer", "quantity": "20 علبه" }),
    )
    .await;
}

#[laravel::test]
async fn a_repeated_delivery_is_stored_once(app: Application) {
    let body = delivery("wamid-2", "محتاج كونجستال 20 قرص");
    let signature = signature(SECRET, &body);

    for _ in 0..2 {
        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature.clone())
            .body(body.clone())
            .await
            .assert_ok();
    }

    let messages: u64 = laravel::db::table("messages").count().await.unwrap();
    let listings: u64 = laravel::db::table("listings").count().await.unwrap();

    assert_eq!(messages, 1);
    assert_eq!(listings, 1);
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

    let listings: u64 = laravel::db::table("listings").count().await.unwrap();

    assert_eq!(listings, 0);
}
