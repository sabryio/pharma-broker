//! Ingest, the inbox, and the reader.
//!
//! WHICH CASES ASSUME SQLITE. The suite runs on `sqlite://:memory:` per test, and a green here does
//! not prove the same rule on Postgres. Three cases depend on engine behaviour and are marked where
//! they sit:
//!
//! - `a_copy_that_raced_its_owner_steps_aside_when_the_reader_runs` builds the race by hand, because
//!   this engine assigns ids at commit under one writer and cannot produce it from two requests.
//! - `a_second_reading_for_one_message_cannot_be_written` proves the unique index refuses the second
//!   row. That rule is engine-independent - an index refuses on both - which is why it replaced a
//!   check that only held on one.
//! - `an_expired_claim_is_given_back_without_spending_an_attempt` compares epoch seconds in SQL, which
//!   both engines store as integers here; nothing about it is dialect-specific, but it has not been
//!   run anywhere else.
//!
//! To run the ingest and matching cases against Postgres, see "The Postgres pass" in AGENTS.md.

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

/// The signature is over "<timestamp>.<body>" and the receiver refuses a delivery whose timestamp is
/// outside a five minute window, so a test signs with the clock it is running on rather than a fixed
/// number - a constant here would start failing the moment the window went in, which is exactly what
/// happened, and it is the window doing its job rather than a broken test.
fn timestamp_now() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or(0);

    // Quantised to thirty seconds, because the signature is computed from this and the header is
    // sent separately: two calls a second apart would sign one timestamp and send another, and the
    // receiver would refuse a delivery that is perfectly good. The window tolerates the offset.
    ((seconds / 30) * 30).to_string()
}

/// What the model reads in a post, installed for as long as the guard lives.
///
/// The reader has no rules behind it any more, so a test that wants an offer has to say what the
/// model said about that post: the fake answers by looking for a word from the post in the text it
/// was given, and a post no entry names gets an empty object, which the reader refuses.
fn model_reads(replies: &[(&str, serde_json::Value)]) -> laravel::http::client::HttpFake {
    let table: Vec<(String, String)> = replies
        .iter()
        .map(|(needle, reply)| {
            let body = json!({ "choices": [{ "message": { "content": reply.to_string() } }] }).to_string();

            ((*needle).to_owned(), body)
        })
        .collect();

    laravel::http::client::fake().with("*chat/completions*", move |request: &laravel::http::client::Request| {
        let post = request.data()["messages"][1]["content"]
            .as_str()
            .unwrap_or_default()
            .to_owned();

        table
            .iter()
            .find(|(needle, _)| post.contains(needle.as_str()))
            .map(|(_, body)| body.clone())
            .unwrap_or_else(|| json!({ "choices": [{ "message": { "content": "{}" } }] }).to_string())
    })
}

fn signature(secret: &str, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{}.{body}", timestamp_now()).as_bytes());

    format!("v1={}", hex::encode(mac.finalize().into_bytes()))
}

fn delivery(id: &str, text: &str) -> String {
    json!({
        // One delivery id per post: whatsclaw mints one per delivery, and the inbox is keyed on it,
        // so a constant here would make every post after the first look like a retry of it.
        "id": format!("{id}-delivery"),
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

/// Every stored message id, oldest first, so a test can drive the reading it cares about instead of
/// waiting for the queue to get to it.
async fn message_ids() -> Vec<i64> {
    use laravel::db::AssertSqlSafe;

    laravel::db::transaction(async |tx| {
        let rows = tx
            .query(AssertSqlSafe("select id from messages order by id".to_owned()))
            .select()
            .await?;

        rows.iter()
            .map(|row| row.try_get::<i64>("id"))
            .collect::<laravel::Result<Vec<_>>>()
    })
    .await
    .unwrap_or_default()
}

/// The same delivery, posted in a named group: two copies of one post differ only in where they were
/// posted, which is exactly the case the fingerprint is there for.
fn delivery_in(id: &str, text: &str, peer: &str) -> String {
    let mut value: serde_json::Value = serde_json::from_str(&delivery(id, text)).unwrap_or_default();
    value["data"]["message"]["peer"] = serde_json::json!(peer);
    value["data"]["message"]["chat"] = serde_json::json!(peer);
    value.to_string()
}

/// The same delivery from a named sender.
fn delivery_from(id: &str, text: &str, sender: &str) -> String {
    let mut value: serde_json::Value = serde_json::from_str(&delivery(id, text)).unwrap_or_default();
    value["data"]["message"]["sender_number"] = serde_json::json!(sender);
    value["data"]["message"]["sender"] = serde_json::json!(format!("{sender}@s.whatsapp.net"));
    value["data"]["message"]["sender_jid"] = serde_json::json!(format!("{sender}@s.whatsapp.net"));
    value.to_string()
}

/// The inbox as a debugging line: state, attempts and the last error of every delivery.
async fn inbox_summary() -> String {
    use laravel::db::AssertSqlSafe;

    laravel::db::transaction(async |tx| {
        let rows = tx
            .query(AssertSqlSafe(
                "select delivery_id, state, attempts, coalesce(error, '') as error from webhook_inbox order by id"
                    .to_owned(),
            ))
            .select()
            .await?;

        let mut summary = Vec::new();

        for row in rows.iter() {
            summary.push(format!(
                "{}:{}:{}:{}",
                row.try_get::<String>("delivery_id").unwrap_or_default(),
                row.try_get::<String>("state").unwrap_or_default(),
                row.try_get::<i64>("attempts").unwrap_or(-1),
                row.try_get::<String>("error").unwrap_or_default(),
            ));
        }

        Ok(summary.join(" | "))
    })
    .await
    .unwrap_or_else(|_| "unreadable".to_owned())
}

/// Wait for the follow-up work the receiver queues after its answer. The receiver deliberately
/// does not wait for it, so a test cannot assert on it the moment the response lands.
async fn wait_for_count(table: &str, expected: u64) {
    for _ in 0..600 {
        // The webhook answers before it works, so a test that only waits is racing the task that
        // does the reading. Driving the sweep here makes the wait deterministic: a delivery the
        // runtime has not got to yet is picked up by the same code that would pick it up in
        // production after a crash.
        //
        // A row a starved task claimed and never finished is put back first. That is what the
        // two-minute claim timeout does in production; a test cannot wait two minutes, and pretending
        // the row is not stuck would make this helper lie about what it is waiting for.
        let _ = app::http::handlers::whatsclaw_webhooks::sweep().await;
        let count: u64 = laravel::db::table(table).count().await.unwrap();

        if count == expected {
            return;
        }

        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    let count: u64 = laravel::db::table(table).count().await.unwrap();

    if count != expected {
        // Say which path the delivery took rather than only that the table is short: a row stuck in
        // the inbox, a row that spent its attempts, and a row that was never written are three
        // different defects, and a bare count cannot tell them apart.
        let state = inbox_summary().await;

        panic!("{table} never reached {expected} (found {count}); inbox: {state}");
    }
}

#[laravel::test]
async fn a_signed_delivery_is_stored_and_read_into_an_offer(app: Application) {
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);
    let user = signed_in().await;
    let body = delivery("wamid-1", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-1")
        .body(body)
        .await
        .assert_status(202)
        .assert_json_path("stored", true);

    wait_for_count("messages", 1).await;
    app.assert_database_has("messages", json!({ "external_id": "wamid-1" }))
        .await;
    wait_for_count("offers", 1).await;
    app.assert_database_has(
        "offers",
        json!({ "medication_name": "اوجمنتين", "concentration": "1جم" }),
    )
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
    let _model = model_reads(&[(
        "محتاج",
        json!({ "kind": "request", "medication_name": "كونجستال", "confidence": 88 }),
    )]);
    let body = delivery("wamid-2", "محتاج كونجستال 20 قرص");
    let signature = signature(SECRET, &body);

    // The first delivery is stored and answered 202; the second is the same delivery id, so it is
    // answered 200 "duplicate" rather than being stored and parsed again.
    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature.clone())
        .header("x-whatsclaw-timestamp", timestamp_now())
        .body(body.clone())
        .await
        .assert_status(202);

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature)
        .header("x-whatsclaw-timestamp", timestamp_now())
        .body(body)
        .await
        .assert_ok()
        .assert_json_path("status", "duplicate");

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
        .header("x-whatsclaw-timestamp", timestamp_now())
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
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-1")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("messages", 1).await;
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
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);
    let user = signed_in().await;
    let body = delivery("wamid-9", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .body(body)
        .await
        .assert_status(202);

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
        .header("x-whatsclaw-timestamp", timestamp_now())
        .body(body)
        .await
        .assert_status(202);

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
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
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
    let _model = model_reads(&[
        (
            "متوفر",
            json!({ "kind": "offer", "medication_name": "اوجمنتين", "confidence": 90 }),
        ),
        (
            "محتاج",
            json!({ "kind": "request", "medication_name": "كونجستال", "confidence": 88 }),
        ),
    ]);
    let user = signed_in().await;
    for (id, text) in [
        ("wamid-30", "متوفر اوجمنتين 20 علبه"),
        ("wamid-31", "محتاج كونجستال 20 قرص"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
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
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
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

/// A reply that is not JSON at all is a failed reading, and the reply itself is kept.
///
/// The mock fakes the model's words and nothing else: this case is about what the server does with
/// them. Red if the raw reply stops being stored - once the rules are gone, that string is the only
/// evidence of what the model actually said.
#[laravel::test]
async fn a_reply_that_is_not_json_is_recorded_with_the_reply_kept(app: Application) {
    let _model = model_says("عندي اوجمنتين متاح");

    let body = delivery("wamid-100", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-100")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("message_readings", 1).await;

    let raw: Option<String> = laravel::db::table("message_readings")
        .value("raw_output")
        .await
        .unwrap();
    let error: Option<String> = laravel::db::table("message_readings").value("error").await.unwrap();

    assert_eq!(raw.as_deref(), Some("عندي اوجمنتين متاح"));
    assert!(error.is_some(), "a reply that is not JSON is a failure with a reason");
    assert_eq!(laravel::db::table("offers").count().await.unwrap(), 0);
}

/// The keys are right and the kind is neither offer nor request: still a failed reading, still with
/// the reply kept. This is the case a heuristic stand-in for the model would quietly pass.
#[laravel::test]
async fn a_reply_with_an_unknown_kind_is_recorded_with_the_reply_kept(app: Application) {
    let _model =
        model_says(r#"{"kind":"question","medication_name":"اوجمنتين","concentration":"1جم","confidence":70}"#);

    let body = delivery("wamid-101", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-101")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("message_readings", 1).await;

    let raw: Option<String> = laravel::db::table("message_readings")
        .value("raw_output")
        .await
        .unwrap();
    let error: Option<String> = laravel::db::table("message_readings").value("error").await.unwrap();

    assert!(
        raw.unwrap_or_default().contains("question"),
        "the reply is kept verbatim"
    );
    assert!(error.is_some());
    assert_eq!(laravel::db::table("offers").count().await.unwrap(), 0);
    assert_eq!(laravel::db::table("requests").count().await.unwrap(), 0);
}

async fn enqueue_inbox(delivery_id: &str, body: &str, state: &str, claimed_at: Option<i64>) {
    use laravel::db::AssertSqlSafe;

    laravel::db::transaction(async |tx| {
        let mut query = tx.query(AssertSqlSafe(
            "insert into webhook_inbox (delivery_id, event, body, state, attempts, claimed_at, claimed_by, created_at, updated_at) \
             values (?, 'message.received', ?, ?, 1, ?, 'someone-else', '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                .to_owned(),
        ));

        query = match claimed_at {
            Some(at) => query.bind(delivery_id.to_owned()).bind(body.to_owned()).bind(state.to_owned()).bind(at),
            None => query
                .bind(delivery_id.to_owned())
                .bind(body.to_owned())
                .bind(state.to_owned())
                .bind(Option::<i64>::None),
        };

        query.statement().await?;

        Ok(())
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn a_delivery_older_than_the_window_is_refused(app: Application) {
    let body = delivery("wamid-30", "متوفر اوجمنتين 20 علبه سعر 95");
    let stale = (timestamp_now().parse::<i64>().unwrap_or(0) - 3600).to_string();
    let signature = {
        let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(SECRET.as_bytes()).unwrap();
        hmac::Mac::update(&mut mac, format!("{stale}.{body}").as_bytes());
        format!(
            "v1={}",
            mac.finalize()
                .into_bytes()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        )
    };

    // 401 rather than 400: a delivery whose timestamp is outside the window is an authentication
    // decision, not a malformed request. Red if the window is dropped - a captured delivery would
    // then stay valid forever and could be replayed.
    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature)
        .header("x-whatsclaw-timestamp", stale)
        .body(body)
        .await
        .assert_status(401);

    let messages: u64 = laravel::db::table("messages").count().await.unwrap();
    assert_eq!(messages, 0, "a refused delivery must not be stored");
}

#[laravel::test]
async fn the_sweep_takes_back_a_delivery_whose_work_never_ran(app: Application) {
    // The route is not used here: this case is about the sweep alone.
    let _ = &app;
    let body = delivery("wamid-31", "متوفر اوجمنتين 20 علبه سعر 95");

    // A delivery that was stored and then abandoned: the row is there and the work never happened,
    // which is what a process dying between the answer and the reading leaves behind.

    enqueue_inbox("wamid-31-delivery", &body, "stored", None).await;

    let taken = app::http::handlers::whatsclaw_webhooks::sweep().await.unwrap();

    assert_eq!(taken, 1, "the sweep should have taken the abandoned delivery");
    wait_for_count("messages", 1).await;

    // And it is not offered again once it is done.
    let again = app::http::handlers::whatsclaw_webhooks::sweep().await.unwrap();
    assert_eq!(again, 0, "a finished delivery must not be taken twice");
}

#[laravel::test]
async fn a_claimed_delivery_is_not_taken_while_the_claim_is_live(app: Application) {
    let _ = &app;
    let body = delivery("wamid-32", "متوفر اوجمنتين 20 علبه سعر 95");
    let now = timestamp_now().parse::<i64>().unwrap_or(0);

    // Somebody is working on it right now: the claim is fresh, so the sweep must leave it alone.
    // Red if the claim is dropped - two readers of one post is a duplicate offer in the shop's data.

    enqueue_inbox("wamid-32-delivery", &body, "processing", Some(now)).await;

    let taken = app::http::handlers::whatsclaw_webhooks::sweep().await.unwrap();

    assert_eq!(taken, 0, "a live claim must not be taken back");
    let messages: u64 = laravel::db::table("messages").count().await.unwrap();
    assert_eq!(messages, 0);
}

/// A claim that expired is not an attempt that failed.
///
/// A worker that died, or a box that was busy, gave no answer about the message - so giving the row
/// back must leave its retry budget alone. Red if expiry spends an attempt: three unlucky sweeps would
/// retire a post that was never actually tried.
#[laravel::test]
async fn an_expired_claim_is_given_back_without_spending_an_attempt(app: Application) {
    let _ = &app;
    let body = delivery("wamid-120", "متوفر اوجمنتين 20 علبه سعر 95");
    let stale = timestamp_now().parse::<i64>().unwrap_or(0) - 600;

    enqueue_inbox("wamid-120-delivery", &body, "processing", Some(stale)).await;

    // One attempt already spent on an earlier real failure.
    laravel::db::transaction(async |tx| {
        tx.query(laravel::db::AssertSqlSafe(
            "update webhook_inbox set attempts = 1 where delivery_id = 'wamid-120-delivery'".to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    let taken = app::http::handlers::whatsclaw_webhooks::sweep().await.unwrap();

    assert_eq!(taken, 1, "an abandoned claim is due again");

    let (state, attempts): (String, i64) = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe(
                "select state, attempts from webhook_inbox where delivery_id = 'wamid-120-delivery'".to_owned(),
            ))
            .select()
            .await?;

        let row = rows.first().expect("the row is still there");

        Ok((row.try_get::<String>("state")?, row.try_get::<i64>("attempts")?))
    })
    .await
    .unwrap();

    assert_eq!(attempts, 1, "expiry is not a failure, so it must not spend an attempt");
    assert_ne!(state, "processing", "the row was taken back from the dead worker");
}

/// A delivery that fails says so, and says which path it took.
///
/// The row is the only place a person can see why a message was never read, so the state and the
/// reason both have to be there. Red if a failure is recorded as done, or the reason is dropped.
#[laravel::test]
async fn a_failing_delivery_is_recorded_as_failed_with_the_reason_it_took(app: Application) {
    let _ = &app;

    // A stored body that is not a delivery at all: the work cannot even start, which is the path this
    // case names.
    enqueue_inbox("wamid-121-delivery", "{ not a delivery", "stored", None).await;

    // The helper writes its rows with one attempt already spent; this case is about the one the
    // failure itself spends, so the count starts from zero.
    laravel::db::transaction(async |tx| {
        tx.query(laravel::db::AssertSqlSafe(
            "update webhook_inbox set attempts = 0 where delivery_id = 'wamid-121-delivery'".to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    let taken = app::http::handlers::whatsclaw_webhooks::sweep().await.unwrap();
    assert_eq!(taken, 1);

    let (state, attempts, error): (String, i64, Option<String>) = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe(
                "select state, attempts, error from webhook_inbox where delivery_id = 'wamid-121-delivery'".to_owned(),
            ))
            .select()
            .await?;

        let row = rows.first().expect("the row is still there");

        Ok((
            row.try_get::<String>("state")?,
            row.try_get::<i64>("attempts")?,
            row.try_get::<Option<String>>("error")?,
        ))
    })
    .await
    .unwrap();

    assert_eq!(
        state, "failed",
        "a delivery that could not be worked is failed, not done"
    );
    assert_eq!(attempts, 1, "a failure that came back with a reason spends one attempt");
    assert!(
        error.unwrap_or_default().contains("not a delivery"),
        "the reason names the path the row took"
    );
}

/// The model's exact words, for the cases where the reply itself is what is under test.
fn model_says(content: &str) -> laravel::http::client::HttpFake {
    laravel::http::client::fake().with(
        "*chat/completions*",
        json!({ "choices": [{ "message": { "content": content } }] }),
    )
}

/// The model chooses the pairing, and its reason is stored as it wrote it.
///
/// The fake fakes the reply and nothing else: what is asserted is what the server did with it. Red if
/// the reason is dropped, or if Rust starts deciding on its own - the pairing here is one no name
/// comparison would make, since the two posts spell the drug differently.
#[laravel::test]
async fn the_matcher_stores_the_pairing_and_the_reason_the_model_gave(app: Application) {
    let user = signed_in().await;

    {
        let _reads = model_reads(&[
            (
                "متوفر",
                json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
            ),
            (
                "محتاج",
                json!({ "kind": "request", "medication_name": "اوجمنتين", "confidence": 88 }),
            ),
        ]);

        for (id, text) in [
            ("wamid-200", "متوفر اوجمنتين 20 علبه سعر 95"),
            ("wamid-201", "محتاج اوجمنتين 5 علب"),
        ] {
            let body = delivery(id, text);

            app.post("/webhooks/whatsclaw")
                .header("content-type", "application/json")
                .header("x-whatsclaw-signature", signature(SECRET, &body))
                .header("x-whatsclaw-timestamp", timestamp_now())
                .body(body)
                .await
                .assert_status(202);
        }

        wait_for_count("offers", 1).await;
        wait_for_count("requests", 1).await;
    }

    let request_id: i64 = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe("select id from requests limit 1".to_owned()))
            .select()
            .await?;

        rows.first().expect("one request").try_get::<i64>("id")
    })
    .await
    .unwrap();

    let reason = "نفس الدوا بنفس التركيز، والكمية تكفي";
    let _matcher = model_says(&json!([{ "post_id": request_id, "reason": reason }]).to_string());

    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 1)
        .assert_json_path("considered", 1);

    let (stored, stored_reason): (i64, String) = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe(
                "select request_id, reason from matches limit 1".to_owned(),
            ))
            .select()
            .await?;

        let row = rows.first().expect("one match");

        Ok((row.try_get::<i64>("request_id")?, row.try_get::<String>("reason")?))
    })
    .await
    .unwrap();

    assert_eq!(stored, request_id, "the pairing is the one the model named");
    assert_eq!(stored_reason, reason, "the reason is the model's own words");
}

/// A post's stated quantity reaches the page, and the pairing never sees it as a field.
///
/// Two claims, and the second is the one worth testing. The quantity is stored on the reading with the
/// words it came from and the marker saying who read it, so a shop asking "how many" gets the number
/// that was already in the post. And the matcher is not given it: the question it sends names the post,
/// the medication and the concentration, and no quantity key - so a quantity can be shown and corrected
/// without becoming a factor in a decision that currently works.
#[laravel::test]
async fn a_stated_quantity_reaches_the_page_and_never_the_matcher(app: Application) {
    let user = signed_in().await;

    {
        let _reads = model_reads(&[
            (
                "متوفر",
                json!({
                    "kind": "offer",
                    "medication_name": "اوجمنتين",
                    "concentration": "1جم",
                    "quantity": "20",
                    "unit": "علبه",
                    "quantity_text": "20 علبه",
                    "confidence": 90
                }),
            ),
            (
                "محتاج",
                json!({ "kind": "request", "medication_name": "اوجمنتين", "confidence": 88 }),
            ),
        ]);

        for (id, text) in [
            ("wamid-220", "متوفر اوجمنتين 1جم - 20 علبه - 95"),
            ("wamid-221", "محتاج اوجمنتين 5 علب"),
        ] {
            let body = delivery(id, text);

            app.post("/webhooks/whatsclaw")
                .header("content-type", "application/json")
                .header("x-whatsclaw-signature", signature(SECRET, &body))
                .header("x-whatsclaw-timestamp", timestamp_now())
                .body(body)
                .await
                .assert_status(202);
        }

        wait_for_count("offers", 1).await;
        wait_for_count("requests", 1).await;
    }

    // The page gets the number, the word for it, the sentence it came from, and who read it.
    let offers = app.get("/api/offers").acting_as(&user).await.assert_ok().json();
    let row = &offers["data"][0];

    assert_eq!(row["quantity"], "20", "the stated quantity reaches the page: {row}");
    assert_eq!(row["unit"], "علبه");
    assert_eq!(row["quantity_text"], "20 علبه");
    assert_eq!(row["reading_source"], "model", "the row says who read it: {row}");

    let request_id: i64 = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe("select id from requests limit 1".to_owned()))
            .select()
            .await?;

        rows.first().expect("one request").try_get::<i64>("id")
    })
    .await
    .unwrap();

    let _matcher = model_says(&json!([{ "post_id": request_id, "reason": "same medication" }]).to_string());

    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 1);

    let asked: String = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe(
                "select asked from matches limit 1".to_owned(),
            ))
            .select()
            .await?;

        rows.first().expect("one match").try_get::<String>("asked")
    })
    .await
    .unwrap();

    assert!(
        asked.contains("متوفر اوجمنتين"),
        "the question carries the post: {asked}"
    );
    assert!(
        !asked.contains("\"quantity\""),
        "the matcher is given no quantity field to score on: {asked}"
    );
}

/// The pairing carries the question and the answer that produced it.
///
/// Reproducibility here is not determinism. A reviewer reproduces the decision by reading what the
/// model was shown and what it said, which is what a shop needs when it asks why two posts are
/// together - not the ability to run the same function twice and get the same integer. Red if the
/// basis is dropped: the pairing would keep its reason sentence and stay unexplainable, and a reparse
/// would move the ground under it with nothing recording what it had been.
#[laravel::test]
async fn a_pairing_carries_the_question_and_the_answer_that_made_it(app: Application) {
    let user = signed_in().await;

    {
        let _reads = model_reads(&[
            (
                "متوفر",
                json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
            ),
            (
                "محتاج",
                json!({ "kind": "request", "medication_name": "اوجمنتين", "confidence": 88 }),
            ),
        ]);

        for (id, text) in [
            ("wamid-210", "متوفر اوجمنتين 20 علبه سعر 95"),
            ("wamid-211", "محتاج اوجمنتين 5 علب"),
        ] {
            let body = delivery(id, text);

            app.post("/webhooks/whatsclaw")
                .header("content-type", "application/json")
                .header("x-whatsclaw-signature", signature(SECRET, &body))
                .header("x-whatsclaw-timestamp", timestamp_now())
                .body(body)
                .await
                .assert_status(202);
        }

        wait_for_count("offers", 1).await;
        wait_for_count("requests", 1).await;
    }

    let request_id: i64 = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe("select id from requests limit 1".to_owned()))
            .select()
            .await?;

        rows.first().expect("one request").try_get::<i64>("id")
    })
    .await
    .unwrap();

    let reason = "نفس الدوا بنفس التركيز، والكمية تكفي";
    let reply = json!([{ "post_id": request_id, "reason": reason }]).to_string();
    let _matcher = model_says(&reply);

    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 1);

    let (asked, answer, model, prompt_version): (String, String, String, String) =
        laravel::db::transaction(async |tx| {
            let rows = tx
                .query(laravel::db::AssertSqlSafe(
                    "select asked, answer, model, prompt_version from matches limit 1".to_owned(),
                ))
                .select()
                .await?;

            let row = rows.first().expect("one match");

            Ok((
                row.try_get::<String>("asked")?,
                row.try_get::<String>("answer")?,
                row.try_get::<String>("model")?,
                row.try_get::<String>("prompt_version")?,
            ))
        })
        .await
        .unwrap();

    // The question is the one the model was actually asked, verbatim: the offer's own words and the
    // candidate it was offered, not a description rebuilt from tables that have moved since.
    assert!(
        asked.contains("متوفر اوجمنتين 20 علبه"),
        "the post the model read is in the question: {asked}"
    );
    assert!(
        asked.contains("اوجمنتين"),
        "the candidate it was offered is in the question: {asked}"
    );
    assert_eq!(
        answer, reply,
        "the raw reply is kept as it came back, before it was parsed"
    );
    assert_eq!(prompt_version, "match-v1", "the pairing says which prompt asked");
    assert!(!model.trim().is_empty(), "the pairing says which model answered");
}

/// A pairing the decoder cannot read is skipped and counted, and a re-suggested pair is already paired.
///
/// Red if `run` decodes the pairings as a set - one refused value then answers a single error and
/// pairs nothing - and red if a skipped pairing is silently created again: the second run suggests the
/// same pair the table already holds, and the unique index, not the run's memory of the table, is what
/// says so. The two numbers are asserted apart, because "could not read it" and "it is already there"
/// are different facts and one number for both would hide which happened.
#[laravel::test]
async fn a_run_skips_an_unreadable_pairing_and_counts_it_apart_from_an_existing_one(app: Application) {
    let user = signed_in().await;

    {
        let _reads = model_reads(&[
            (
                "متوفر",
                json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
            ),
            (
                "محتاج",
                json!({ "kind": "request", "medication_name": "اوجمنتين", "confidence": 88 }),
            ),
        ]);

        for (id, text) in [
            ("wamid-260", "متوفر اوجمنتين 20 علبه سعر 95"),
            ("wamid-261", "محتاج اوجمنتين 5 علب"),
        ] {
            let body = delivery(id, text);

            app.post("/webhooks/whatsclaw")
                .header("content-type", "application/json")
                .header("x-whatsclaw-signature", signature(SECRET, &body))
                .header("x-whatsclaw-timestamp", timestamp_now())
                .body(body)
                .await
                .assert_status(202);
        }

        wait_for_count("offers", 1).await;
        wait_for_count("requests", 1).await;
    }

    let request_id: i64 = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe("select id from requests limit 1".to_owned()))
            .select()
            .await?;

        rows.first().expect("one request").try_get::<i64>("id")
    })
    .await
    .unwrap();

    let _matcher = model_says(&json!([{ "post_id": request_id, "reason": "نفس الدوا بنفس التركيز" }]).to_string());

    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 1)
        .assert_json_path("skipped.pairings", 0);

    // A value the decoder refuses in the pairing's own row, of the kind the seed produced by accident.
    laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        tx.query(AssertSqlSafe("update matches set agreed_price = 'x'".to_owned()))
            .statement()
            .await?;

        Ok(())
    })
    .await
    .unwrap();

    // The model suggests the same pair again. The run cannot see the pairing - it will not decode -
    // so it tries to write it, and the unique index is what stops a second row existing.
    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 0)
        .assert_json_path("already", 1)
        .assert_json_path("skipped.pairings", 1);

    let pairings: u64 = laravel::db::table("matches").count().await.unwrap();
    assert_eq!(
        pairings, 1,
        "a pairing that could not be read was written a second time"
    );
}

/// A curated spelling is what makes two posts one medication, and the model is told so.
///
/// Red if the matcher stops resolving names through the curation tables: the model is handed the words
/// the shop typed, "اوجمنتين" on both sides of a master curated as "Augmentin", and the pairing then
/// depends on the model already knowing the brand rather than on the shop having curated it. The
/// assertion is on what the model was sent, because the model is what decides - a fake that answers
/// "pair them" cannot tell the two versions apart.
#[laravel::test]
async fn a_curated_spelling_is_what_tells_the_matcher_two_posts_are_one_medication(app: Application) {
    let user = signed_in().await;

    // The shop curated the spelling: the medication's own name is Augmentin, and "اوجمنتين" is one of
    // the spellings it arrives as.
    laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        tx.query(AssertSqlSafe(
            "insert into master_medications (name, created_at, updated_at) \
             values ('Augmentin', '2026-12-21T12:00:00Z', '2026-12-21T12:00:00Z')"
                .to_owned(),
        ))
        .statement()
        .await?;

        tx.query(AssertSqlSafe(
            "insert into medication_aliases (alias, master_medication_id, created_at, updated_at) \
             select 'اوجمنتين', max(id), '2026-12-21T12:00:00Z', '2026-12-21T12:00:00Z' from master_medications"
                .to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    {
        let _reads = model_reads(&[
            (
                "متوفر",
                json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
            ),
            (
                "محتاج",
                json!({ "kind": "request", "medication_name": "اوجمنتين", "confidence": 88 }),
            ),
        ]);

        for (id, text) in [
            ("wamid-300", "متوفر اوجمنتين 20 علبه سعر 95"),
            ("wamid-301", "محتاج اوجمنتين 5 علب"),
        ] {
            let body = delivery(id, text);

            app.post("/webhooks/whatsclaw")
                .header("content-type", "application/json")
                .header("x-whatsclaw-signature", signature(SECRET, &body))
                .header("x-whatsclaw-timestamp", timestamp_now())
                .body(body)
                .await
                .assert_status(202);
        }

        wait_for_count("offers", 1).await;
        wait_for_count("requests", 1).await;
    }

    let seen: std::sync::Arc<std::sync::Mutex<Vec<String>>> = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = std::sync::Arc::clone(&seen);
    let _matcher =
        laravel::http::client::fake().with("*chat/completions*", move |request: &laravel::http::client::Request| {
            recorded.lock().expect("the record").push(
                request.data()["messages"][1]["content"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            );

            json!({ "choices": [{ "message": { "content": "[]" } }] }).to_string()
        });

    app.post("/api/matches/run").acting_as(&user).await.assert_ok();

    let sent = seen.lock().expect("the record").join("\n");
    assert!(!sent.is_empty(), "the matcher was never asked");
    assert!(
        sent.contains("Augmentin"),
        "the model was not told the curated name: {sent}"
    );
    assert!(
        !sent.contains("\"medication_name\":\"اوجمنتين\""),
        "the model was handed the raw spelling instead of the curated name: {sent}"
    );
}

/// Two names the shop curated to two different medications are never offered to the model.
///
/// The safety floor under the model, and the reason it is not a rule engine: it fires only where the
/// shop's own dictionary already says these are two medicines, so refusing honours the curation rather
/// than guessing. Red if the filter is dropped - the model would be offered a pair the shop has already
/// ruled out, and would pair it - and red if the refusal is not reported, because a pair that silently
/// never appears is worse than one that is refused out loud.
#[laravel::test]
async fn a_pair_of_two_curated_medications_never_reaches_the_model(app: Application) {
    let user = signed_in().await;

    // Two medications the shop has named, and one spelling attached to the first.
    laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        for name in ["Augmentin", "لوسك"] {
            tx.query(AssertSqlSafe(format!(
                "insert into master_medications (name, created_at, updated_at) \
                 values ('{name}', '2026-12-21T12:00:00Z', '2026-12-21T12:00:00Z')"
            )))
            .statement()
            .await?;
        }

        tx.query(AssertSqlSafe(
            "insert into medication_aliases (alias, master_medication_id, created_at, updated_at) \
             select 'اوجمنتين', id, '2026-12-21T12:00:00Z', '2026-12-21T12:00:00Z' \
             from master_medications where name = 'Augmentin'"
                .to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    {
        let _reads = model_reads(&[
            (
                "متوفر",
                json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
            ),
            (
                "محتاج",
                json!({ "kind": "request", "medication_name": "لوسك", "confidence": 88 }),
            ),
        ]);

        for (id, text) in [
            ("wamid-310", "متوفر اوجمنتين 20 علبه سعر 95"),
            ("wamid-311", "محتاج لوسك 5 علب"),
        ] {
            let body = delivery(id, text);

            app.post("/webhooks/whatsclaw")
                .header("content-type", "application/json")
                .header("x-whatsclaw-signature", signature(SECRET, &body))
                .header("x-whatsclaw-timestamp", timestamp_now())
                .body(body)
                .await
                .assert_status(202);
        }

        wait_for_count("offers", 1).await;
        wait_for_count("requests", 1).await;
    }

    let request_id: i64 = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe("select id from requests limit 1".to_owned()))
            .select()
            .await?;

        rows.first().expect("one request").try_get::<i64>("id")
    })
    .await
    .unwrap();

    // The model would pair them if it were asked. It is not asked.
    let asked: std::sync::Arc<std::sync::atomic::AtomicUsize> =
        std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let calls = std::sync::Arc::clone(&asked);
    let _matcher = laravel::http::client::fake().with(
        "*chat/completions*",
        move |_request: &laravel::http::client::Request| {
            calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);

            json!({ "choices": [{ "message": { "content": json!([{ "post_id": request_id, "reason": "same drug" }]).to_string() } }] })
                .to_string()
        },
    );

    let body = app.post("/api/matches/run").acting_as(&user).await.assert_ok().json();

    assert_eq!(
        asked.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "the model was asked about a pair the shop had already ruled out: {body}"
    );
    assert_eq!(body["added"], 0);
    assert_eq!(body["refused"], 1, "the refusal is counted: {body}");

    let reason = body["refusals"][0]["reason"].as_str().unwrap_or_default();
    assert!(
        reason.contains("Augmentin"),
        "the refusal names the first medication: {reason}"
    );
    assert!(reason.contains("لوسك"), "the refusal names the second: {reason}");
}

/// A name nobody curated still goes to the model, because the model is what judges those.
///
/// The other half of the floor: the filter must not become a rule engine. Red if an uncurated name is
/// treated as a different medication - the case the matcher exists for, two spellings nobody has taught
/// the dictionary yet, would stop pairing.
#[laravel::test]
async fn an_uncurated_name_still_reaches_the_model(app: Application) {
    let user = signed_in().await;

    laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        tx.query(AssertSqlSafe(
            "insert into master_medications (name, created_at, updated_at) \
             values ('Augmentin', '2026-12-21T12:00:00Z', '2026-12-21T12:00:00Z')"
                .to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    {
        let _reads = model_reads(&[
            (
                "متوفر",
                json!({ "kind": "offer", "medication_name": "اوجمنتين", "confidence": 90 }),
            ),
            (
                "محتاج",
                json!({ "kind": "request", "medication_name": "فولتارين", "confidence": 88 }),
            ),
        ]);

        for (id, text) in [
            ("wamid-320", "متوفر اوجمنتين 20 علبه"),
            ("wamid-321", "محتاج فولتارين 5 علب"),
        ] {
            let body = delivery(id, text);

            app.post("/webhooks/whatsclaw")
                .header("content-type", "application/json")
                .header("x-whatsclaw-signature", signature(SECRET, &body))
                .header("x-whatsclaw-timestamp", timestamp_now())
                .body(body)
                .await
                .assert_status(202);
        }

        wait_for_count("offers", 1).await;
        wait_for_count("requests", 1).await;
    }

    let request_id: i64 = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe("select id from requests limit 1".to_owned()))
            .select()
            .await?;

        rows.first().expect("one request").try_get::<i64>("id")
    })
    .await
    .unwrap();

    let _matcher =
        model_says(&json!([{ "post_id": request_id, "reason": "same drug, spelled differently" }]).to_string());

    let body = app.post("/api/matches/run").acting_as(&user).await.assert_ok().json();

    assert_eq!(body["refused"], 0, "nothing was refused: {body}");
    assert_eq!(body["added"], 1, "the model decided, as it should: {body}");
}

/// Every decision a curator makes is on the record, with the words it was about.
///
/// Red if a mutation stops recording: the assertion names the action, the subject and the detail, so a
/// record that appears with the wrong shape fails as loudly as one that is missing. The detail is the
/// half that matters a year later - a rename says both names, an alias says the spelling, a new
/// medication says what it is called - because the rows themselves can be renamed or deleted later and
/// an id alone then points at nothing.
#[laravel::test]
async fn the_curation_mutations_are_recorded_with_the_words_they_were_about(app: Application) {
    let user = signed_in().await;

    let created = app
        .post("/api/medications")
        .acting_as(&user)
        .header("content-type", "application/json")
        .body(json!({ "name": "Augmentin", "form": "tablet" }).to_string())
        .await
        .assert_ok()
        .json();
    let master = created["id"].as_i64().expect("an id");

    app.patch(format!("/api/medications/{master}"))
        .acting_as(&user)
        .header("content-type", "application/json")
        .body(json!({ "name": "Augmentin 1g", "form": "tablet" }).to_string())
        .await
        .assert_ok();

    app.post("/api/medications/aliases")
        .acting_as(&user)
        .header("content-type", "application/json")
        .body(json!({ "alias": "اوجمنتين", "master_medication_id": master }).to_string())
        .await
        .assert_ok();

    let recorded = audit_rows().await;
    assert_eq!(
        recorded,
        vec![
            (
                "medication.created".to_owned(),
                "master_medication".to_owned(),
                master,
                Some("Augmentin".to_owned())
            ),
            (
                "medication.renamed".to_owned(),
                "master_medication".to_owned(),
                master,
                Some("Augmentin → Augmentin 1g".to_owned())
            ),
            (
                "medication.alias_added".to_owned(),
                "master_medication".to_owned(),
                master,
                Some("اوجمنتين".to_owned())
            ),
        ],
        "the curation decisions are not on the record"
    );
}

/// Prioritising and un-prioritising a medication are decisions, and a deleted message says what went.
///
/// Red if either mutation stops recording. The message's record is the one that has to carry more than
/// an id: the row is gone afterwards, so the detail names the chat, the gateway's id and the first of
/// what it said - otherwise the record points at nothing.
#[laravel::test]
async fn the_priority_and_message_mutations_are_recorded_and_a_deleted_message_says_what_went(app: Application) {
    let user = signed_in().await;

    let created = app
        .post("/api/medications")
        .acting_as(&user)
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك", "form": "tablet" }).to_string())
        .await
        .assert_ok()
        .json();
    let master = created["id"].as_i64().expect("an id");

    let priority = app
        .post("/api/priority-medications")
        .acting_as(&user)
        .header("content-type", "application/json")
        .body(json!({ "master_medication_id": master }).to_string())
        .await
        .assert_ok()
        .json();
    let priority_id = priority["id"].as_i64().expect("an id");

    app.delete(format!("/api/priority-medications/{priority_id}"))
        .acting_as(&user)
        .await
        .assert_ok();

    // A message with no reading behind it, so the delete is allowed rather than refused with 409.
    // No fake is installed on purpose: a reading that succeeds turns this message into an offer, the
    // offer makes it load-bearing, and the delete then answers 409 - which is a race between the
    // reading and the delete, not a fact about the test. With the model unreachable the delivery is
    // stored and read by nobody, which is the state this case is about.
    let message_id = {
        let body = delivery("wamid-900", "متوفر لوسك 20 علبه");

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);

        wait_for_count("messages", 1).await;

        laravel::db::transaction(async |tx| {
            use laravel::db::AssertSqlSafe;

            let rows = tx
                .query(AssertSqlSafe("select max(id) as id from messages".to_owned()))
                .select()
                .await?;

            Ok(rows
                .first()
                .map(|row| row.try_get::<i64>("id"))
                .transpose()?
                .unwrap_or(0))
        })
        .await
        .unwrap()
    };

    app.delete(format!("/api/messages/{message_id}"))
        .acting_as(&user)
        .await
        .assert_ok();

    let recorded = audit_rows().await;
    let actions: Vec<&str> = recorded.iter().map(|(action, _, _, _)| action.as_str()).collect();
    assert!(
        actions.contains(&"priority.added"),
        "prioritising was not recorded: {actions:?}"
    );
    assert!(
        actions.contains(&"priority.removed"),
        "un-prioritising was not recorded: {actions:?}"
    );

    let added = recorded
        .iter()
        .find(|(action, _, _, _)| action == "priority.added")
        .expect("the priority record");
    assert_eq!(added.3.as_deref(), Some("prioritised from the beginning"));

    let deleted = recorded
        .iter()
        .find(|(action, _, _, _)| action == "message.deleted")
        .expect("the message record");
    assert_eq!(deleted.1, "message");
    assert_eq!(deleted.2, message_id);

    let detail = deleted.3.as_deref().unwrap_or_default();
    assert!(
        detail.contains("wamid-900"),
        "the record does not name the gateway's id: {detail}"
    );
    assert!(
        detail.contains("لوسك"),
        "the record does not carry what the message said: {detail}"
    );
}

/// The audit rows, oldest first, as (action, subject_type, subject_id, detail).
async fn audit_rows() -> Vec<(String, String, i64, Option<String>)> {
    laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe(
                "select action, subject_type, subject_id, detail from audit_events order by id".to_owned(),
            ))
            .select()
            .await?;

        let mut out = Vec::new();

        for row in rows.iter() {
            out.push((
                row.try_get::<String>("action")?,
                row.try_get::<String>("subject_type")?,
                row.try_get::<i64>("subject_id")?,
                row.try_get::<Option<String>>("detail")?,
            ));
        }

        Ok(out)
    })
    .await
    .unwrap()
}

/// A model that says `[]` has decided there is no match, and nothing is stored.
///
/// Red if Rust pairs on its own when the model declines: the whole point of moving the decision is
/// that `[]` means none, and a name comparison would happily pair these two.
#[laravel::test]
async fn the_matcher_stores_nothing_when_the_model_says_none(app: Application) {
    let user = signed_in().await;

    {
        let _reads = model_reads(&[
            (
                "متوفر",
                json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
            ),
            (
                "محتاج",
                json!({ "kind": "request", "medication_name": "اوجمنتين", "confidence": 88 }),
            ),
        ]);

        for (id, text) in [
            ("wamid-210", "متوفر اوجمنتين 20 علبه سعر 95"),
            ("wamid-211", "محتاج اوجمنتين 5 علب"),
        ] {
            let body = delivery(id, text);

            app.post("/webhooks/whatsclaw")
                .header("content-type", "application/json")
                .header("x-whatsclaw-signature", signature(SECRET, &body))
                .header("x-whatsclaw-timestamp", timestamp_now())
                .body(body)
                .await
                .assert_status(202);
        }

        wait_for_count("offers", 1).await;
        wait_for_count("requests", 1).await;
    }

    let _matcher = model_says("[]");

    app.post("/api/matches/run")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("added", 0)
        .assert_json_path("considered", 1);

    let matches: u64 = laravel::db::table("matches").count().await.unwrap();
    assert_eq!(matches, 0, "the model said none, so there is no pairing");
}

/// One post seen in several groups says which groups, from the copies that point back at it.
///
/// The post is one row and the copies are messages carrying `reading_message_id`, so the groups are a
/// fact about the messages rather than a column on the offer. Red if that join is dropped: the shop
/// sees one offer and cannot tell where it was advertised, which is the question it actually asks.
#[laravel::test]
async fn one_offer_says_which_groups_the_post_was_seen_in(app: Application) {
    let user = signed_in().await;
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);

    for (id, peer, group) in [
        ("wamid-g1", "group-a@g.us", "صيدليات الجيزة"),
        ("wamid-g2", "group-b@g.us", "صيدليات المهندسين"),
    ] {
        let mut body =
            serde_json::from_str::<serde_json::Value>(&delivery_in(id, "متوفر اوجمنتين 20 علبه سعر 95", peer)).unwrap();
        body["data"]["message"]["group_name"] = json!(group);
        let body = body.to_string();

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("messages", 2).await;
    wait_for_count("offers", 1).await;

    let answer = app.get("/api/offers").acting_as(&user).await;
    answer
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.groups.0", "صيدليات الجيزة")
        .assert_json_path("data.0.groups.1", "صيدليات المهندسين");
}

/// One post is one reading, one offer, and the database is what says so.
///
/// The reader's own check is a read, and two workers can both pass it. This case pins the rule
/// underneath: a second reading for the same message cannot be written at all. Red if the unique
/// index is dropped - the second insert would succeed and the shop would see one post twice.
#[laravel::test]
async fn a_second_reading_for_one_message_cannot_be_written(app: Application) {
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);

    let body = delivery("wamid-122", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("message_readings", 1).await;

    let message_id = message_ids().await[0];

    let second = laravel::db::transaction(async |tx| {
        tx.query(laravel::db::AssertSqlSafe(
            "insert into message_readings (message_id, source, prompt_version, created_at, updated_at) \
             values (?, 'model', 'v1', '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                .to_owned(),
        ))
        .bind(message_id)
        .statement()
        .await
    })
    .await;

    assert!(
        second.is_err(),
        "the table must refuse a second reading for one message"
    );

    // And dispatching the reader again changes nothing.
    let _ = (app::jobs::ParseMessage { message_id }).dispatch().await;

    let readings: u64 = laravel::db::table("message_readings").count().await.unwrap();
    let offers: u64 = laravel::db::table("offers").count().await.unwrap();

    assert_eq!(readings, 1);
    assert_eq!(offers, 1);
}

#[laravel::test]
async fn the_same_post_in_two_groups_is_one_offer(app: Application) {
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);
    // The shop posts the same text in two groups. Two messages, because each really was posted in
    // that group - and one offer, because it is one offer. Red if the fingerprint stops being
    // consulted: the second copy would be read again and the shop would see the offer twice.
    for (id, peer) in [("wamid-40", "group-a@g.us"), ("wamid-41", "group-b@g.us")] {
        let body = delivery_in(id, "متوفر اوجمنتين 20 علبه سعر 95", peer);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("messages", 2).await;

    // Drive the reader for both messages rather than racing the queue: the reader is idempotent, so
    // reading the copy must produce nothing - which is the second half of what this case asserts.
    for id in message_ids().await {
        let _ = (app::jobs::ParseMessage { message_id: id }).dispatch().await;
    }

    wait_for_count("offers", 1).await;

    // Give a second reading every chance to appear before saying there is only one.
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;

    let offers: u64 = laravel::db::table("offers").count().await.unwrap();
    let readings: u64 = laravel::db::table("message_readings").count().await.unwrap();

    assert_eq!(offers, 1, "one post is one offer, however many groups it was posted in");
    assert_eq!(readings, 1, "the second copy must reuse the reading, not buy another");

    // And the copy says what it is: it records whose reading it reused.
    let reused: u64 = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe(
                "select count(*) as total from messages where reading_message_id is not null".to_owned(),
            ))
            .select()
            .await?;

        rows.first()
            .map(|row| row.try_get::<i64>("total"))
            .transpose()
            .map(|total| total.unwrap_or(0) as u64)
    })
    .await
    .unwrap_or(0);
    assert_eq!(reused, 1, "the copy records the message whose reading it reused");
}

#[laravel::test]
async fn two_shops_posting_the_same_text_are_two_offers(app: Application) {
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);
    // Two different people offering the same medicine at the same price are two real offers. Red if
    // the sender leaves the fingerprint: they would collapse into one and a shop would lose its post.
    for (id, sender) in [("wamid-42", "201000000001"), ("wamid-43", "201000000002")] {
        let body = delivery_from(id, "متوفر اوجمنتين 20 علبه سعر 95", sender);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("messages", 2).await;
    wait_for_count("offers", 2).await;

    let offers: u64 = laravel::db::table("offers").count().await.unwrap();
    assert_eq!(offers, 2);
}

#[laravel::test]
async fn the_same_shop_posting_a_new_price_is_a_new_post(app: Application) {
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);
    // Same sender, same words, a different price: a new post, not a copy. Red if the figures leave the
    // fingerprint - the shop's second offer at the new price would vanish into the first.
    for (id, price) in [("wamid-44", "95"), ("wamid-45", "90")] {
        let body = delivery(id, &format!("متوفر اوجمنتين 20 علبه سعر {price}"));

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("messages", 2).await;
    wait_for_count("offers", 2).await;

    let offers: u64 = laravel::db::table("offers").count().await.unwrap();
    assert_eq!(offers, 2);
}

#[laravel::test]
async fn reading_the_same_message_twice_does_not_double_the_offer(app: Application) {
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);
    let body = delivery("wamid-46", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("offers", 1).await;

    // A reparse somebody asks for on purpose, and a retried delivery: neither may write a second
    // offer. Red if the reader stops checking for an existing reading.
    let id = message_ids().await.first().copied().unwrap_or(0);
    let _ = (app::jobs::ParseMessage { message_id: id }).dispatch().await;
    let _ = (app::jobs::ParseMessage { message_id: id }).dispatch().await;

    let offers: u64 = laravel::db::table("offers").count().await.unwrap();
    let readings: u64 = laravel::db::table("message_readings").count().await.unwrap();

    assert_eq!(offers, 1, "one message is one offer, however many times it is read");
    assert_eq!(readings, 1);
}

#[laravel::test]
async fn the_copy_points_backwards_at_the_post_that_owns_it(app: Application) {
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);
    // A seller cross-posts to three groups within seconds, so the copies can be in flight together
    // and a lookup followed by an insert is not atomic. What keeps that safe is the rule this case
    // pins: a copy only ever points at an earlier message. Without it the two copies of one post can
    // point at each other, the post has no owner, and the shop sees two messages and no offer - which
    // is exactly what happened before this filter went in.
    for (id, peer) in [("wamid-50", "group-a@g.us"), ("wamid-51", "group-b@g.us")] {
        let body = delivery_in(id, "متوفر اوجمنتين 20 علبه سعر 95", peer);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("messages", 2).await;

    let owners: u64 = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe(
                "select count(*) as total from messages where reading_message_id is null".to_owned(),
            ))
            .select()
            .await?;

        rows.first()
            .map(|row| row.try_get::<i64>("total"))
            .transpose()
            .map(|total| total.unwrap_or(0) as u64)
    })
    .await
    .unwrap_or(0);

    assert_eq!(owners, 1, "one post has exactly one owner, however many copies arrive");

    // And the copy points at the earlier message, never the other way round.
    let backwards: u64 = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe(
                "select count(*) as total from messages where reading_message_id is not null \
                 and reading_message_id < id"
                    .to_owned(),
            ))
            .select()
            .await?;

        rows.first()
            .map(|row| row.try_get::<i64>("total"))
            .transpose()
            .map(|total| total.unwrap_or(0) as u64)
    })
    .await
    .unwrap_or(0);

    assert_eq!(backwards, 1, "a copy points at the post that was already there");
}

#[laravel::test]
async fn a_pairing_whose_offer_cannot_be_read_is_shown_and_the_offer_is_named(app: Application) {
    let _model = model_reads(&[
        (
            "متوفر",
            json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
        ),
        (
            "محتاج",
            json!({ "kind": "request", "medication_name": "اوجمنتين", "confidence": 88 }),
        ),
    ]);
    let user = signed_in().await;

    // A pairing, made the way the app makes one.
    for (id, text) in [
        ("wamid-60", "متوفر اوجمنتين 20 علبه سعر 95"),
        ("wamid-61", "محتاج اوجمنتين 5 علب حتى 100"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("offers", 1).await;
    wait_for_count("requests", 1).await;

    // The pairing is written directly rather than through the matcher: this case is about the list
    // reading a row it cannot decode, not about what the matcher pairs.
    laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        tx.query(AssertSqlSafe(
            "insert into matches (offer_id, request_id, reason, status, created_at, updated_at) \
             select (select min(id) from offers), (select min(id) from requests), 'نفس الدوا', 'pending', \
             '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z'"
                .to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    // Then a value the decoder refuses, of the kind that used to take the whole page down: a REAL in
    // a whole-number column. Red if the list goes back to decoding the result set in one go - the
    // request fails and the page prints one sentence where every pairing belongs.
    let offer_id: i64 = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        tx.query(AssertSqlSafe("update offers set confidence = 92.5".to_owned()))
            .statement()
            .await?;

        let rows = tx
            .query(AssertSqlSafe("select id from offers order by id limit 1".to_owned()))
            .select()
            .await?;

        rows.first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()
            .map(|id| id.unwrap_or(0))
    })
    .await
    .unwrap_or(0);

    // The pairing is still shown - the offer is what could not be read - and the id is named under
    // the side it belongs to, so the page can say which side is missing instead of "the offer is gone".
    let answer = app.get("/api/matches").acting_as(&user).await;
    answer
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.offer", serde_json::Value::Null)
        .assert_json_path("sides_unreadable.offers.0", offer_id)
        .assert_json_count_at("unreadable", 0);
}

#[laravel::test]
async fn the_offers_list_shows_the_rows_it_can_read_and_names_the_one_it_cannot(app: Application) {
    let user = signed_in().await;
    let _model = model_reads(&[
        (
            "اوجمنتين",
            json!({ "kind": "offer", "medication_name": "اوجمنتين", "confidence": 90 }),
        ),
        (
            "لوسك",
            json!({ "kind": "offer", "medication_name": "لوسك", "confidence": 88 }),
        ),
        (
            "كونجستال",
            json!({ "kind": "offer", "medication_name": "كونجستال", "confidence": 86 }),
        ),
    ]);

    for (id, text) in [
        ("wamid-70", "متوفر اوجمنتين 20 علبه سعر 95"),
        ("wamid-71", "متوفر لوسك 10 علبه سعر 60"),
        ("wamid-72", "متوفر كونجستال 5 علب سعر 30"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("offers", 3).await;

    // One malformed value, the kind the seed produced by accident: a REAL in a whole-number column.
    let broken: i64 = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe("select id from offers order by id limit 1".to_owned()))
            .select()
            .await?;

        let id = rows
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0);

        tx.query(AssertSqlSafe(
            "update offers set confidence = 92.5 where id = ?".to_owned(),
        ))
        .bind(id)
        .statement()
        .await?;

        Ok(id)
    })
    .await
    .unwrap_or(0);

    // Three rows in the table, two readable: the page shows two and names the third, rather than
    // failing and showing nothing. Red if the list goes back to decoding the page as a set.
    app.get("/api/offers")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2)
        .assert_json_path("unreadable.0", broken)
        .assert_json_path("total", 3);
}

#[laravel::test]
async fn reclassifying_an_offer_moves_it_and_records_what_it_cost(app: Application) {
    let _model = model_reads(&[
        (
            "متوفر",
            json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
        ),
        (
            "محتاج",
            json!({ "kind": "request", "medication_name": "اوجمنتين", "confidence": 88 }),
        ),
    ]);
    let user = signed_in().await;

    for (id, text) in [
        ("wamid-80", "متوفر اوجمنتين 20 علبه سعر 95"),
        ("wamid-81", "محتاج اوجمنتين 5 علب حتى 100"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("offers", 1).await;
    wait_for_count("requests", 1).await;

    // A pairing on the offer, so the move has something to remove and the count is not a constant.
    laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        tx.query(AssertSqlSafe(
            "insert into matches (offer_id, request_id, reason, status, created_at, updated_at) \
             select (select min(id) from offers), (select min(id) from requests), 'نفس الدوا', 'pending', \
             '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z'"
                .to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    let offer_id: i64 = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe("select min(id) as id from offers".to_owned()))
            .select()
            .await?;

        rows.first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()
            .map(|id| id.unwrap_or(0))
    })
    .await
    .unwrap_or(0);

    // The body carries nothing: the row is in the path and the actor is the session.
    app.post(format!("/api/offers/{offer_id}/reclassify"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("moved", true)
        .assert_json_path("kind", "request")
        .assert_json_path("matches_removed", 1);

    // The offer is gone, a request stands in its place, and no pairing survived on the old side.
    let offers: u64 = laravel::db::table("offers").count().await.unwrap();
    let requests: u64 = laravel::db::table("requests").count().await.unwrap();
    let matches: u64 = laravel::db::table("matches").count().await.unwrap();

    assert_eq!(offers, 0, "the moved row must not still be an offer");
    assert_eq!(requests, 2, "the move makes a request out of it");
    assert_eq!(
        matches, 0,
        "a pairing of a row that is no longer an offer cannot survive"
    );

    // And the move is explainable: who, which row, which way, and what it cost.
    let detail: String = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe(
                "select detail from audit_events where action = 'offer.reclassified' order by id desc limit 1"
                    .to_owned(),
            ))
            .select()
            .await?;

        rows.first()
            .map(|row| row.try_get::<String>("detail"))
            .transpose()
            .map(|detail| detail.unwrap_or_default())
    })
    .await
    .unwrap_or_default();

    assert!(
        detail.contains("moved to request #"),
        "the record names where it went: {detail}"
    );
    assert!(
        detail.contains("1 pairing(s) removed"),
        "the record says what it cost: {detail}"
    );
}

#[laravel::test]
async fn a_copy_that_raced_its_owner_steps_aside_when_the_reader_runs(app: Application) {
    let _model = model_reads(&[(
        "اوجمنتين",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
    )]);
    // The simultaneous case: two deliveries land together, and on a database whose ids come from a
    // sequence the earlier row is not visible to the later one's lookup until it commits, so both
    // can decide they are the owner. By the time the reader runs, both are committed - so the reader
    // asks again, and the later one steps aside instead of buying a second model call.
    //
    // Built by hand because this database assigns ids at commit under one writer, so the race cannot
    // be produced from two requests here; the state it leaves behind can be produced exactly.
    let owner_body = delivery("wamid-90", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &owner_body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .body(owner_body)
        .await
        .assert_status(202);

    wait_for_count("messages", 1).await;
    drain_owner().await;

    let owner_id: i64 = message_ids().await.first().copied().unwrap_or(0);

    // The copy, inserted with the same fingerprint and no link - exactly what the race leaves.
    let copy_id: i64 = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe(
                "select fingerprint from messages where id = ?".to_owned(),
            ))
            .bind(owner_id)
            .select()
            .await?;

        let fingerprint: String = rows
            .first()
            .map(|row| row.try_get::<String>("fingerprint"))
            .transpose()?
            .unwrap_or_default();

        tx.query(AssertSqlSafe(
            "insert into messages (external_id, direction, peer, chat, kind, body, fingerprint, \
             participant_id, chat_id, created_at, updated_at) values ('wamid-91-race', 'in', \
             'group-b@g.us', 'group-b@g.us', 'text', 'متوفر اوجمنتين 20 علبه سعر 95', ?, 1, 1, \
             '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                .to_owned(),
        ))
        .bind(fingerprint)
        .statement()
        .await?;

        let rows = tx
            .query(AssertSqlSafe("select max(id) as id from messages".to_owned()))
            .select()
            .await?;

        rows.first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()
            .map(|id| id.unwrap_or(0))
    })
    .await
    .unwrap_or(0);

    assert!(
        copy_id > owner_id,
        "the copy must be the later row for this to mean anything"
    );

    let _ = (app::jobs::ParseMessage { message_id: copy_id }).dispatch().await;

    // One offer, and the copy now points at its owner. Red if the reader stops asking again - the
    // copy would be read and the shop would see the same post twice.
    let offers: u64 = laravel::db::table("offers").count().await.unwrap();
    assert_eq!(offers, 1, "a copy that raced its owner must not be read");

    let linked: i64 = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe(
                "select coalesce(reading_message_id, 0) as owner from messages where id = ?".to_owned(),
            ))
            .bind(copy_id)
            .select()
            .await?;

        rows.first()
            .map(|row| row.try_get::<i64>("owner"))
            .transpose()
            .map(|owner| owner.unwrap_or(0))
    })
    .await
    .unwrap_or(0);

    assert_eq!(linked, owner_id, "the copy points at the post that owns it");
}

/// Read the owner that is already there, so the copy in the next step meets a read post.
async fn drain_owner() {
    for id in message_ids().await {
        let _ = (app::jobs::ParseMessage { message_id: id }).dispatch().await;
    }
}

// ---------------------------------------------------------------------------------------------
// Lists that meet a row this version cannot read.
//
// Each case corrupts one row by hand - a value the decoder refuses, of the kind an older version or
// a bad import leaves behind - and asserts both halves: the rows that decode are still shown, and the
// one that did not is named. Every one of them is red if the route goes back to decoding its result
// set in one go.
// ---------------------------------------------------------------------------------------------

/// One pairing this version cannot read costs that pairing, not the list.
///
/// Red if the matches list decodes the pairings as a set: the request fails and the reviewer sees one
/// sentence where the pairing that did decode belongs.
#[laravel::test]
async fn one_unreadable_pairing_does_not_blank_the_matches_list(app: Application) {
    let _model = model_reads(&[
        (
            "متوفر",
            json!({ "kind": "offer", "medication_name": "اوجمنتين", "concentration": "1جم", "confidence": 90 }),
        ),
        (
            "محتاج",
            json!({ "kind": "request", "medication_name": "اوجمنتين", "confidence": 88 }),
        ),
    ]);
    let user = signed_in().await;

    for (id, text) in [
        ("wamid-80", "متوفر اوجمنتين 20 علبه سعر 95"),
        ("wamid-81", "محتاج اوجمنتين 5 علب حتى 100"),
        ("wamid-82", "محتاج اوجمنتين 3 علب حتى 90"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("offers", 1).await;
    wait_for_count("requests", 2).await;

    // Two pairings against the one offer, written directly: this case is about the list reading a
    // pairing it cannot decode, not about what the matcher pairs.
    let broken = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        tx.query(AssertSqlSafe(
            "insert into matches (offer_id, request_id, reason, status, created_at, updated_at) \
             select (select min(id) from offers), id, 'نفس الدوا', 'pending', \
             '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z' from requests order by id"
                .to_owned(),
        ))
        .statement()
        .await?;

        // A status the enum does not know: the pairing cannot be read, and the other one still can.
        tx.query(AssertSqlSafe(
            "update matches set status = 'ghost' where id = (select max(id) from matches)".to_owned(),
        ))
        .statement()
        .await?;

        let rows = tx
            .query(AssertSqlSafe("select max(id) as id from matches".to_owned()))
            .select()
            .await?;

        Ok(rows
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0))
    })
    .await
    .unwrap();

    app.get("/api/matches")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("unreadable.0", broken)
        .assert_json_count_at("sides_unreadable.offers", 0)
        // The count is the table's, not the rows that decoded: the pairing is still in the shop's data.
        .assert_json_path("total", 2);
}

/// The priorities list shows the rows it can read and names the one it cannot.
///
/// Red if the list goes back to `get()` on the whole table: a value the decoder refuses fails the
/// request and the shop sees one sentence where every prioritised medication belongs.
#[laravel::test]
async fn the_priority_list_shows_the_rows_it_can_read_and_names_the_one_it_cannot(app: Application) {
    let user = signed_in().await;

    let broken = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        // Two medications the shop prioritises, written directly: this case is about the list reading
        // a row it cannot decode, not about the form that adds one.
        for name in ["اوجمنتين", "لوسك"] {
            tx.query(AssertSqlSafe(
                "insert into master_medications (name, created_at, updated_at) \
                 values (?, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                    .to_owned(),
            ))
            .bind(name.to_owned())
            .statement()
            .await?;
        }

        tx.query(AssertSqlSafe(
            "insert into priority_medications (master_medication_id, active_from, created_at, updated_at) \
             select id, null, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z' from master_medications order by id"
                .to_owned(),
        ))
        .statement()
        .await?;

        // A time column holding something that is not a time, which no screen and no form would write
        // but an older version or a hand import can.
        tx.query(AssertSqlSafe(
            "update priority_medications set created_at = 'not-a-time' \
             where id = (select max(id) from priority_medications)"
                .to_owned(),
        ))
        .statement()
        .await?;

        let rows = tx
            .query(AssertSqlSafe(
                "select max(id) as id from priority_medications".to_owned(),
            ))
            .select()
            .await?;

        Ok(rows
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0))
    })
    .await
    .unwrap();

    app.get("/api/priority-medications")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("unreadable.0", broken)
        .assert_json_path("total", 2);
}

/// A priority whose medication cannot be read is still shown, with the id it points at.
///
/// Red if the list goes back to `get()` on the medications, or if a missing medication goes back to
/// being printed as an empty name: an unreadable medication would then look like one with no name.
#[laravel::test]
async fn a_priority_whose_medication_cannot_be_read_is_shown_with_the_medication_id(app: Application) {
    let user = signed_in().await;

    let master = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        tx.query(AssertSqlSafe(
            "insert into master_medications (name, created_at, updated_at) \
             values ('كونجستال', '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                .to_owned(),
        ))
        .statement()
        .await?;

        let rows = tx
            .query(AssertSqlSafe("select max(id) as id from master_medications".to_owned()))
            .select()
            .await?;

        let id = rows
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0);

        tx.query(AssertSqlSafe(
            "insert into priority_medications (master_medication_id, active_from, created_at, updated_at) \
             values (?, null, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                .to_owned(),
        ))
        .bind(id)
        .statement()
        .await?;

        tx.query(AssertSqlSafe(
            "update master_medications set created_at = 'not-a-time' where id = ?".to_owned(),
        ))
        .bind(id)
        .statement()
        .await?;

        Ok(id)
    })
    .await
    .unwrap();

    app.get("/api/priority-medications")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        // The row stays and still says which medication it prioritises; only the name is missing.
        .assert_json_path("data.0.master_medication_id", master)
        .assert_json_path("data.0.name", serde_json::Value::Null)
        .assert_json_path("medications_unreadable.0", master)
        .assert_json_path("total", 1);
}

/// The raw messages list shows the rows it can read and names the one it cannot.
///
/// Red if the list goes back to reading the page's messages as a set: one value the decoder refuses
/// fails the request and the shop sees an error where every message belongs. The ids are known before
/// the model read, so a row that cannot be decoded is named rather than dropped.
#[laravel::test]
async fn the_message_list_shows_the_rows_it_can_read_and_names_the_one_it_cannot(app: Application) {
    let _model = model_reads(&[(
        "متوفر",
        json!({ "kind": "offer", "medication_name": "اوجمنتين", "confidence": 90 }),
    )]);
    let user = signed_in().await;

    for (id, text) in [
        ("wamid-90", "متوفر اوجمنتين 20 علبه سعر 95"),
        ("wamid-91", "متوفر اوجمنتين 10 علب سعر 90"),
        ("wamid-92", "متوفر اوجمنتين 5 علب سعر 88"),
    ] {
        let body = delivery(id, text);

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_status(202);
    }

    wait_for_count("messages", 3).await;

    let broken = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        let rows = tx
            .query(AssertSqlSafe("select max(id) as id from messages".to_owned()))
            .select()
            .await?;

        let id = rows
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0);

        // A time column holding something that is not a time: the row exists, this version cannot
        // read it, and the list has to say which one rather than return two of three.
        tx.query(AssertSqlSafe(
            "update messages set created_at = 'not-a-time' where id = ?".to_owned(),
        ))
        .bind(id)
        .statement()
        .await?;

        Ok(id)
    })
    .await
    .unwrap();

    app.get("/api/messages")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2)
        .assert_json_path("unreadable.0", broken)
        .assert_json_path("total", 3);
}

/// The medications list shows the rows it can read and names the one it cannot.
///
/// Red if the list goes back to `paginate`, which decodes the page as a set: one value the reader
/// refuses fails the request and the curator sees an empty screen where the shop's medications belong.
#[laravel::test]
async fn the_medications_list_shows_the_rows_it_can_read_and_names_the_one_it_cannot(app: Application) {
    let user = signed_in().await;

    let broken = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        for name in ["اوجمنتين", "لوسك"] {
            tx.query(AssertSqlSafe(
                "insert into master_medications (name, created_at, updated_at) \
                 values (?, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                    .to_owned(),
            ))
            .bind(name.to_owned())
            .statement()
            .await?;
        }

        tx.query(AssertSqlSafe(
            "update master_medications set created_at = 'not-a-time' \
             where id = (select max(id) from master_medications)"
                .to_owned(),
        ))
        .statement()
        .await?;

        let rows = tx
            .query(AssertSqlSafe("select max(id) as id from master_medications".to_owned()))
            .select()
            .await?;

        Ok(rows
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0))
    })
    .await
    .unwrap();

    app.get("/api/medications")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("unreadable.0", broken)
        .assert_json_path("total", 2);
}

/// The people list shows the rows it can read and names the one it cannot.
///
/// Red if the list goes back to decoding the page as a set: one value the reader refuses fails the
/// request, and the shop is told it knows nobody.
#[laravel::test]
async fn the_people_list_shows_the_rows_it_can_read_and_names_the_one_it_cannot(app: Application) {
    let user = signed_in().await;

    let broken = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        for (jid, number) in [
            ("201000000501@s.whatsapp.net", "201000000501"),
            ("201000000502@s.whatsapp.net", "201000000502"),
        ] {
            tx.query(AssertSqlSafe(
                "insert into participants (jid, number, created_at, updated_at) \
                 values (?, ?, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                    .to_owned(),
            ))
            .bind(jid.to_owned())
            .bind(number.to_owned())
            .statement()
            .await?;
        }

        tx.query(AssertSqlSafe(
            "update participants set created_at = 'not-a-time' \
             where id = (select max(id) from participants)"
                .to_owned(),
        ))
        .statement()
        .await?;

        let rows = tx
            .query(AssertSqlSafe("select max(id) as id from participants".to_owned()))
            .select()
            .await?;

        Ok(rows
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0))
    })
    .await
    .unwrap();

    app.get("/api/participants")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("unreadable.0", broken)
        // The count is the table's, not the rows that decoded: the person is still in the shop's data.
        .assert_json_path("total", 2);
}

/// The aliases of one medication show the rows they can read and name the one they cannot.
///
/// Red if the list goes back to decoding the page as a set: one unreadable spelling fails the request,
/// and the curator is told this medication has no other names.
#[laravel::test]
async fn the_alias_list_shows_the_rows_it_can_read_and_names_the_one_it_cannot(app: Application) {
    let user = signed_in().await;

    let (master, broken) = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        tx.query(AssertSqlSafe(
            "insert into master_medications (name, created_at, updated_at) \
             values ('اوجمنتين', '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                .to_owned(),
        ))
        .statement()
        .await?;

        let master = tx
            .query(AssertSqlSafe("select max(id) as id from master_medications".to_owned()))
            .select()
            .await?
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0);

        for alias in ["Augmentin", "اوجمنتين 1جم"] {
            tx.query(AssertSqlSafe(
                "insert into medication_aliases (alias, master_medication_id, created_at, updated_at) \
                 values (?, ?, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                    .to_owned(),
            ))
            .bind(alias.to_owned())
            .bind(master)
            .statement()
            .await?;
        }

        tx.query(AssertSqlSafe(
            "update medication_aliases set created_at = 'not-a-time' \
             where id = (select max(id) from medication_aliases)"
                .to_owned(),
        ))
        .statement()
        .await?;

        let broken = tx
            .query(AssertSqlSafe("select max(id) as id from medication_aliases".to_owned()))
            .select()
            .await?
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0);

        Ok((master, broken))
    })
    .await
    .unwrap();

    app.get(format!("/api/medications/{master}/aliases"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("unreadable.0", broken)
        .assert_json_path("total", 2);
}

/// The groups list shows the conversations it can read and names the one it cannot.
///
/// Red if the list goes back to `paginate`: one unreadable conversation fails the page, and the shop
/// is told it has none.
#[laravel::test]
async fn the_groups_list_shows_the_rows_it_can_read_and_names_the_one_it_cannot(app: Application) {
    let user = signed_in().await;

    let broken = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        for (jid, name) in [
            ("120363000000000001@g.us", "صيدليات الجيزة"),
            ("120363000000000002@g.us", "تداول الأدوية"),
        ] {
            tx.query(AssertSqlSafe(
                "insert into chats (jid, kind, name, created_at, updated_at) \
                 values (?, 'group', ?, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                    .to_owned(),
            ))
            .bind(jid.to_owned())
            .bind(name.to_owned())
            .statement()
            .await?;
        }

        tx.query(AssertSqlSafe(
            "update chats set created_at = 'not-a-time' where id = (select max(id) from chats)".to_owned(),
        ))
        .statement()
        .await?;

        let rows = tx
            .query(AssertSqlSafe("select max(id) as id from chats".to_owned()))
            .select()
            .await?;

        Ok(rows
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0))
    })
    .await
    .unwrap();

    app.get("/api/groups")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("unreadable.0", broken)
        .assert_json_path("total", 2);
}

/// The audit feed shows the decisions it can read and names the one it cannot.
///
/// Red if the feed goes back to collecting the rows with `?` inside the map: one value the reader
/// refuses fails the whole feed, and supervision sees an error where the record belongs.
#[laravel::test]
async fn the_audit_feed_shows_the_events_it_can_read_and_names_the_one_it_cannot(app: Application) {
    let user = signed_in().await;

    let broken = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        for action in ["match.confirmed", "match.rejected"] {
            tx.query(AssertSqlSafe(
                "insert into audit_events (actor_id, action, subject_type, subject_id, detail, created_at, updated_at) \
                 values (null, ?, 'match', 1, null, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                    .to_owned(),
            ))
            .bind(action.to_owned())
            .statement()
            .await?;
        }

        tx.query(AssertSqlSafe(
            "update audit_events set created_at = 'not-a-time' \
             where id = (select max(id) from audit_events)"
                .to_owned(),
        ))
        .statement()
        .await?;

        let rows = tx
            .query(AssertSqlSafe("select max(id) as id from audit_events".to_owned()))
            .select()
            .await?;

        Ok(rows
            .first()
            .map(|row| row.try_get::<i64>("id"))
            .transpose()?
            .unwrap_or(0))
    })
    .await
    .unwrap();

    app.get("/api/audit-events")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("unreadable.0", broken)
        .assert_json_path("total", 2);
}

/// A receipt moves the outbound row forward and a late one does not move it back.
///
/// Red if `message.status` goes back to being answered and dropped: the row would stay on `sent`
/// forever, which is what the messages screen showed before this branch existed.
#[laravel::test]
async fn a_receipt_moves_the_outbound_row_forward_and_never_back(app: Application) {
    use laravel::db::AssertSqlSafe;

    laravel::db::transaction(async |tx| {
        tx.query(AssertSqlSafe(
            "insert into messages (external_id, provider_message_id, direction, peer, chat, kind, \
             state, created_at, updated_at) values ('wa-out-1', 'wamid.out.1', 'outbound', \
             '201000000000', 'direct', 'text', 'sent', 1, 1)"
                .to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    for state in ["read", "delivered"] {
        let body = json!({
            "id": format!("status-{state}"),
            "type": "message.status",
            "created_at": "2026-12-17T11:29:00Z",
            "session_id": "sess_1",
            "data": { "message": {
                "id": "wa-out-1",
                "provider_message_id": "wamid.out.1",
                "direction": "outbound",
                "state": state
            } }
        })
        .to_string();

        app.post("/webhooks/whatsclaw")
            .header("content-type", "application/json")
            .header("x-whatsclaw-signature", signature(SECRET, &body))
            .header("x-whatsclaw-timestamp", timestamp_now())
            .body(body)
            .await
            .assert_ok();
    }

    let state: Option<String> = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(AssertSqlSafe(
                "select state from messages where provider_message_id = 'wamid.out.1'".to_owned(),
            ))
            .select()
            .await?;

        rows.first().map(|row| row.try_get::<String>("state")).transpose()
    })
    .await
    .unwrap();

    assert_eq!(
        state.as_deref(),
        Some("read"),
        "a late delivered must not overwrite read"
    );
}

/// The four things a post states reach the row, with the words each was taken from.
///
/// Red before the columns existed: the insert has nowhere to put them and the query below fails on
/// a column that is not there. Red after, if the reader stops carrying them through: the stored
/// value is null where the model stated one. The words are asserted beside the values because they
/// are the only way a wrong value can be traced back to the sentence it came from.
#[laravel::test]
async fn a_reading_keeps_what_the_post_stated_and_the_words_it_came_from(app: Application) {
    let _model = model_says(
        r#"{"kind":"offer","medication_name":"اوجمنتين","concentration":"1جم","confidence":90,"quantity":"20","unit":"علبة","price":"95","expiry":"2028","quantity_text":"20 علبه","unit_text":"علبه","price_text":"سعر 95","expiry_text":"ت 28"}"#,
    );

    let body = delivery("wamid-140", "متوفر اوجمنتين 20 علبه سعر 95 ت 28");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-140")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("message_readings", 1).await;

    for (column, expected) in [
        ("quantity", "20"),
        ("unit", "علبة"),
        ("price", "95"),
        ("expiry", "2028"),
        ("quantity_text", "20 علبه"),
        ("unit_text", "علبه"),
        ("price_text", "سعر 95"),
        ("expiry_text", "ت 28"),
    ] {
        let stored: Option<String> = laravel::db::table("message_readings").value(column).await.unwrap();

        assert_eq!(stored.as_deref(), Some(expected), "{column} was not kept");
    }
}

/// A post that states no price stores no price, not an empty string.
///
/// The prompt tells the model to leave an unstated field out, and this is the half of that promise
/// the server has to keep: an empty string would read as a price the shop wrote and left blank, and
/// nothing downstream could tell it from one the model never found.
#[laravel::test]
async fn a_post_that_states_no_price_stores_no_price_rather_than_an_empty_one(app: Application) {
    let _model = model_says(
        r#"{"kind":"offer","medication_name":"اوجمنتين","confidence":90,"quantity":"20","unit":"علبة","quantity_text":"20 علبه","unit_text":"علبه"}"#,
    );

    let body = delivery("wamid-141", "متوفر اوجمنتين 20 علبه");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-141")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("message_readings", 1).await;

    let quantity: Option<String> = laravel::db::table("message_readings").value("quantity").await.unwrap();
    let price: Option<String> = laravel::db::table("message_readings").value("price").await.unwrap();
    let expiry: Option<String> = laravel::db::table("message_readings").value("expiry").await.unwrap();

    assert_eq!(quantity.as_deref(), Some("20"), "the stated quantity is kept");
    assert!(price.is_none(), "no price was stated, so none is stored: {price:?}");
    assert!(expiry.is_none(), "no expiry was stated, so none is stored: {expiry:?}");
}

/// The answer the card reads carries what the post stated, taken from the reading.
///
/// Red if the offers list stops attaching them - the card would show a name and a concentration and
/// none of what the shop actually said - and red if an absent value comes back as an empty string,
/// which is why the second half asserts the JSON is null rather than merely falsy.
#[laravel::test]
async fn the_offers_answer_carries_what_the_post_stated(app: Application) {
    let _model = model_says(
        r#"{"kind":"offer","medication_name":"اوجمنتين","concentration":"1جم","confidence":90,"quantity":"20","unit":"علبة","price":"95","expiry":"2028","quantity_text":"20 علبه","unit_text":"علبه","price_text":"سعر 95","expiry_text":"ت 28"}"#,
    );

    let body = delivery("wamid-150", "متوفر اوجمنتين 20 علبه سعر 95 ت 28");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-150")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("offers", 1).await;

    let user = signed_in().await;

    app.get("/api/offers?message_id=1")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.quantity", "20")
        .assert_json_path("data.0.unit", "علبة")
        .assert_json_path("data.0.price", "95")
        .assert_json_path("data.0.expiry", "2028")
        .assert_json_path("data.0.price_text", "سعر 95");
}

/// A post that stated no price answers null, and the row still answers.
///
/// Red if the join to the reading drops a post with nothing stated, or if the field arrives as an
/// empty string: a screen that prints "" for a price is a screen that shows a price the shop never
/// wrote.
#[laravel::test]
async fn a_post_that_stated_no_price_answers_null(app: Application) {
    let _model = model_says(
        r#"{"kind":"offer","medication_name":"اوجمنتين","confidence":90,"quantity":"20","unit":"علبة","quantity_text":"20 علبه","unit_text":"علبه"}"#,
    );

    let body = delivery("wamid-151", "متوفر اوجمنتين 20 علبه");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-151")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("offers", 1).await;

    let user = signed_in().await;

    app.get("/api/offers?message_id=1")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.quantity", "20")
        .assert_json_path("data.0.price", serde_json::Value::Null)
        .assert_json_path("data.0.expiry", serde_json::Value::Null);
}

/// A group whose name the provider does not know arrives as "" with `group_name_known` false, and
/// the row keeps no name rather than an empty one.
///
/// Red before this: the empty string was stored as the chat's name and the message's, so the only
/// "no name" the screens ever saw was a name that happened to be blank - and their fallback for a
/// missing name is the raw JID, which is the thing the wire change was made to stop showing.
#[laravel::test]
async fn a_group_with_no_known_name_is_stored_without_one(app: Application) {
    let _model = model_says(r#"{"kind":"offer","medication_name":"اوجمنتين","confidence":90}"#);

    let mut body: serde_json::Value =
        serde_json::from_str(&delivery("wamid-160", "متوفر اوجمنتين")).unwrap_or_default();
    body["data"]["message"]["group_name"] = serde_json::json!("");
    body["data"]["message"]["group_name_known"] = serde_json::json!(false);
    let body = body.to_string();

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-160")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("messages", 1).await;

    let stored: Option<String> = laravel::db::table("messages").value("group_name").await.unwrap();
    let chat_name: Option<String> = laravel::db::table("chats").value("name").await.unwrap();

    assert!(
        stored.is_none(),
        "an unknown name is stored as none, not as a blank: {stored:?}"
    );
    assert!(
        chat_name.is_none(),
        "the conversation keeps no blank name either: {chat_name:?}"
    );
}

/// A name the provider does know still lands, and so does the known flag beside it being true.
///
/// Red if the normalisation turns every name into "unknown" - the cheap way to pass the case above
/// is to stop storing names at all, and this is the case that refuses it.
#[laravel::test]
async fn a_group_name_the_provider_knows_is_stored(app: Application) {
    let _model = model_says(r#"{"kind":"offer","medication_name":"اوجمنتين","confidence":90}"#);

    let mut body: serde_json::Value =
        serde_json::from_str(&delivery("wamid-161", "متوفر اوجمنتين")).unwrap_or_default();
    body["data"]["message"]["group_name"] = serde_json::json!("صيدليات الجيزة");
    body["data"]["message"]["group_name_known"] = serde_json::json!(true);
    let body = body.to_string();

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-161")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("messages", 1).await;

    let stored: Option<String> = laravel::db::table("messages").value("group_name").await.unwrap();

    assert_eq!(stored.as_deref(), Some("صيدليات الجيزة"));
}

/// A dropped session is remembered, with the reason the gateway gave.
///
/// The event used to be classified, logged and answered 202 with nothing stored, so every screen went
/// on asking `GET /api/status` and a shop whose session dropped mid-morning read "connected" until a
/// reload happened to fail. Red if the handler stops storing: the endpoint would fall back to the
/// probe, which cannot answer in this test, and report "unreachable" instead of what happened.
#[laravel::test]
async fn a_dropped_session_is_remembered_with_the_reason_the_gateway_gave(app: Application) {
    let body = json!({
        "id": "delivery-session-1",
        "type": "session.disconnected",
        "created_at": "2026-12-21T12:00:00Z",
        "session_id": "sess_1",
        "data": { "reason": "logged_out" },
    })
    .to_string();

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "session.disconnected")
        .header("x-whatsclaw-delivery", "delivery-session-1")
        .body(body)
        .await
        .assert_ok();

    let user = signed_in().await;
    let session = app.get("/api/session").acting_as(&user).await.assert_ok().json();

    assert_eq!(session["whatsclaw_status"], "disconnected");
    assert_eq!(session["whatsclaw_reason"], "logged_out");
    assert_eq!(session["whatsclaw_source"], "event");
    assert!(
        session["whatsclaw_since"].as_str().is_some(),
        "the screen cannot say how old a fact with no time is: {session}"
    );
}

/// A post from a group nobody named still says where it came from.
///
/// The list of groups behind an offer is built from the chats the messages belong to, and it used to
/// skip any chat without a name - so the row read "seen in " and stopped, which looks like a group
/// whose name is blank rather than one nobody knows. The group is a fact even when its name is not,
/// so it travels as an empty string and the screen turns that into "Unknown group" through the same
/// helper the raw messages table uses.
#[laravel::test]
async fn an_unnamed_group_still_appears_behind_the_post_it_carried(app: Application) {
    let _model = model_says(r#"{"kind":"offer","medication_name":"اوجمنتين","confidence":90}"#);

    let mut body: serde_json::Value =
        serde_json::from_str(&delivery("wamid-180", "متوفر اوجمنتين")).unwrap_or_default();
    body["data"]["message"]["group_name"] = serde_json::json!("");
    body["data"]["message"]["group_name_known"] = serde_json::json!(false);
    let body = body.to_string();

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-180")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("offers", 1).await;

    let user = signed_in().await;
    let listed = app.get("/api/offers").acting_as(&user).await.assert_ok().json();
    let groups = listed["data"][0]["groups"]
        .as_array()
        .expect("the groups behind the offer");

    assert_eq!(
        groups.len(),
        1,
        "the group the post came from was dropped from the row: {groups:?}"
    );
    assert_eq!(groups[0].as_str(), Some(""), "{groups:?}");
}

/// A post seen in two groups lists the named one first.
///
/// The list is ordered by name, and an empty name sorts before Arabic - so before this, the one group
/// nobody had named came first, in the position a reader treats as the most important. A group whose
/// name is unknown goes last: the row that knows least about itself should not be at the top of a list.
///
/// The fixture is written directly because the matcher is what joins two messages into one post, and
/// what this case is about is the ordering of the answer, not how the post came to be seen twice.
#[laravel::test]
async fn an_unnamed_group_sorts_after_a_named_one_on_the_same_post(app: Application) {
    use laravel::db::AssertSqlSafe;

    let user = signed_in().await;

    laravel::db::transaction(async |tx| {
        tx.query(AssertSqlSafe(
            "insert into chats (id, jid, kind, name, created_at, updated_at) values \
             (901, '120363000000000901@g.us', 'group', 'صيدليات الجيزة', '2026-12-21 10:00:00', '2026-12-21 10:00:00'), \
             (902, '120363000000000902@g.us', 'group', null, '2026-12-21 10:00:00', '2026-12-21 10:00:00')"
                .to_owned(),
        ))
        .statement()
        .await?;

        tx.query(AssertSqlSafe(
            "insert into messages (id, external_id, direction, peer, chat, kind, body, chat_id, created_at, updated_at) values \
             (901, 'wamid-named', 'inbound', '120363000000000901@g.us', 'group', 'text', 'متوفر اوجمنتين', 901, '2026-12-21 10:00:00', '2026-12-21 10:00:00'), \
             (902, 'wamid-unnamed', 'inbound', '120363000000000902@g.us', 'group', 'text', 'متوفر اوجمنتين', 902, '2026-12-21 10:00:00', '2026-12-21 10:00:00')"
                .to_owned(),
        ))
        .statement()
        .await?;

        // One offer, seen in both: the second message is the same post, reached through the reading.
        tx.query(AssertSqlSafe(
            "insert into offers (id, message_id, medication_name, status, confidence, created_at, updated_at) values \
             (901, 901, 'اوجمنتين', 'active', 90, '2026-12-21 10:00:00', '2026-12-21 10:00:00')"
                .to_owned(),
        ))
        .statement()
        .await?;

        tx.query(AssertSqlSafe("update messages set reading_message_id = 901 where id = 902".to_owned()))
            .statement()
            .await?;

        Ok(())
    })
    .await
    .expect("the fixture");

    let listed = app.get("/api/offers").acting_as(&user).await.assert_ok().json();
    let row = listed["data"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"].as_i64() == Some(901)))
        .expect("the offer the fixture wrote");

    assert_eq!(
        row["groups"],
        serde_json::json!(["صيدليات الجيزة", ""]),
        "the unnamed group is not last: {}",
        row["groups"]
    );
}

/// A group the provider could not name at first gets the name it sends later.
///
/// The first message from a group often arrives with `group_name: ""` because the gateway has not
/// cached the name yet, and every message after it carries the name. The chat row is created by the
/// first and found again by the second, so returning early on the existing row left that group called
/// "Unknown group" on every screen for as long as the row lived, with the name sitting in the next
/// delivery - a name the shop had, dropped by the code that stored it.
///
/// Red if `chat_for` goes back to returning the existing row untouched. The third delivery is the
/// other half: a group renamed in WhatsApp keeps the name this shop first learned, because a name that
/// changes under a record people read is worse than an old one.
#[laravel::test]
async fn a_group_name_that_arrives_later_fills_a_name_that_was_never_known(app: Application) {
    let _model = model_says(r#"{"kind":"offer","medication_name":"اوجمنتين","confidence":90}"#);

    let mut unnamed: serde_json::Value =
        serde_json::from_str(&delivery("wamid-170", "متوفر اوجمنتين")).unwrap_or_default();
    unnamed["data"]["message"]["group_name"] = serde_json::json!("");
    unnamed["data"]["message"]["group_name_known"] = serde_json::json!(false);
    let unnamed = unnamed.to_string();

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &unnamed))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-170")
        .body(unnamed)
        .await
        .assert_status(202);

    wait_for_count("messages", 1).await;

    let before: Option<String> = laravel::db::table("chats").value("name").await.unwrap();

    assert!(before.is_none(), "the group started with a name: {before:?}");

    let mut named: serde_json::Value =
        serde_json::from_str(&delivery("wamid-171", "متوفر اوجمنتين 20")).unwrap_or_default();
    named["data"]["message"]["group_name"] = serde_json::json!("صيدليات الجيزة");
    named["data"]["message"]["group_name_known"] = serde_json::json!(true);
    let named = named.to_string();

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &named))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-171")
        .body(named)
        .await
        .assert_status(202);

    wait_for_count("messages", 2).await;

    let filled: Option<String> = laravel::db::table("chats").value("name").await.unwrap();

    assert_eq!(
        filled.as_deref(),
        Some("صيدليات الجيزة"),
        "the name the second delivery carried was thrown away"
    );

    let mut renamed: serde_json::Value =
        serde_json::from_str(&delivery("wamid-172", "متوفر اوجمنتين 30")).unwrap_or_default();
    renamed["data"]["message"]["group_name"] = serde_json::json!("اسم تاني خالص");
    renamed["data"]["message"]["group_name_known"] = serde_json::json!(true);
    let renamed = renamed.to_string();

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &renamed))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-172")
        .body(renamed)
        .await
        .assert_status(202);

    wait_for_count("messages", 3).await;

    let kept: Option<String> = laravel::db::table("chats").value("name").await.unwrap();

    assert_eq!(
        kept.as_deref(),
        Some("صيدليات الجيزة"),
        "a rename overwrote the name a record already carries"
    );
}

/// A model that wraps its answer in a fence, and types its numbers as numbers, still produces a
/// reading - through the real `read` path, not just through the parser's own helpers.
///
/// Red when `read` stops pulling the object out of the reply: the unit case above tests the helper,
/// this one tests that the helper is the one being used, which is the difference between a function
/// that works and a function that is called. Red, too, when the numeric fields stop being read as
/// text: the reading fails to parse and the post is stored unread.
#[laravel::test]
async fn a_reply_in_a_fence_with_numbers_still_reads(app: Application) {
    let _model = model_says(
        "```json\n{\"kind\":\"Offer\",\"medication_name\":\"اوجمنتين\",\"quantity\":20,\"unit\":\"علبة\",\"price\":95,\"confidence\":90}\n```",
    );

    let body = delivery("wamid-170", "متوفر اوجمنتين 20 علبه سعر 95");

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-170")
        .body(body)
        .await
        .assert_status(202);

    wait_for_count("message_readings", 1).await;

    let name: Option<String> = laravel::db::table("message_readings")
        .value("medication_name")
        .await
        .unwrap();
    let quantity: Option<String> = laravel::db::table("message_readings").value("quantity").await.unwrap();
    let error: Option<String> = laravel::db::table("message_readings").value("error").await.unwrap();

    assert!(error.is_none(), "a fenced reply is not a failure: {error:?}");
    assert_eq!(name.as_deref(), Some("اوجمنتين"));
    assert_eq!(quantity.as_deref(), Some("20"), "a number is read as its text");
}

/// An outbound message is echoed back to the webhook, and it is not a post.
///
/// whatsclaw fans everything on the session to its webhooks, including what this app sent. Reading
/// our own words would store a message the shop never wrote and, worse, let the model read it as an
/// offer - medicine on the board that nobody offered. Red before the guard: the row was stored and
/// queued for reading like any other.
#[laravel::test]
async fn an_outbound_message_is_recorded_and_not_ingested(app: Application) {
    let mut body: serde_json::Value =
        serde_json::from_str(&delivery("wamid-180", "متوفر اوجمنتين 20 علبه")).unwrap_or_default();
    body["data"]["message"]["direction"] = serde_json::json!("out");
    let body = body.to_string();

    app.post("/webhooks/whatsclaw")
        .header("content-type", "application/json")
        .header("x-whatsclaw-signature", signature(SECRET, &body))
        .header("x-whatsclaw-timestamp", timestamp_now())
        .header("x-whatsclaw-event", "message.received")
        .header("x-whatsclaw-delivery", "delivery-180")
        .body(body)
        .await
        .assert_status(202);

    // The delivery is answered before its work runs, so wait for the work to end rather than for a
    // row that will never come: `done` with no message is the passing shape here.
    for _ in 0..40 {
        let state: Option<String> = laravel::db::table("webhook_inbox")
            .filter(laravel::db::col("delivery_id").eq("delivery-180"))
            .value("state")
            .await
            .unwrap();

        if state.as_deref() == Some("done") {
            break;
        }

        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    let messages: u64 = laravel::db::table("messages").count().await.unwrap();
    let readings: u64 = laravel::db::table("message_readings").count().await.unwrap();

    assert_eq!(messages, 0, "an outbound message is not stored as an incoming one");
    assert_eq!(readings, 0, "and it is never sent to the reader");
}
