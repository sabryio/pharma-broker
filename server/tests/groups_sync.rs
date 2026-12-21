//! The groups sync: what the gateway calls a group now, against what this shop stored.
//!
//! The chats table keeps the name a group had when its first message arrived, on purpose, so a group
//! renamed in WhatsApp keeps its old name here until something asks again. These cases hold the three
//! promises that make asking safe: a rename is written and reported, a second run writes nothing, a
//! name the gateway does not know is never invented, and a group nobody has written in is reported
//! rather than inserted.

use laravel::testing::prelude::*;

use app::models::User;

async fn signed_in() -> User {
    User::factory().create().await.unwrap()
}

/// A conversation this shop has read, with the name the gateway had when the first message arrived.
async fn seed_chat(jid: &str, name: Option<&str>) {
    laravel::db::transaction(async |tx| {
        let at = laravel::now().timestamp();

        tx.query(laravel::db::AssertSqlSafe(
            "insert into chats (jid, kind, name, created_at, updated_at) values (?, ?, ?, ?, ?)".to_owned(),
        ))
        .bind(jid.to_owned())
        .bind("group".to_owned())
        .bind(name.map(str::to_owned))
        .bind(at)
        .bind(at)
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();
}

async fn stored_name(jid: &str) -> Option<String> {
    laravel::db::transaction(async |tx| {
        let rows = tx
            .query(laravel::db::AssertSqlSafe(format!(
                "select name from chats where jid = '{jid}'"
            )))
            .select()
            .await?;

        rows.first()
            .map(|row| row.try_get::<Option<String>>("name"))
            .transpose()
    })
    .await
    .unwrap()
    .flatten()
}

fn gateway(groups: serde_json::Value) -> laravel::http::client::HttpFake {
    laravel::http::client::fake().with("*api/groups*", groups)
}

/// A group renamed in WhatsApp is corrected here, and the answer says which name became which.
///
/// Red if the sync writes nothing: the row keeps the name it had when the first message arrived, which
/// is what a shop sees today as a group that no longer exists. Also red if the answer only reports the
/// state - a sync that corrects a name and says nothing is a sync nobody can tell ran.
#[laravel::test]
async fn a_sync_renames_a_group_the_gateway_knows_by_a_new_name(app: Application) {
    let user = signed_in().await;
    seed_chat("120363000000000001@g.us", Some("تداول الأدوية - الجيزة")).await;

    let _gateway = gateway(serde_json::json!([{
        "id": "120363000000000001@g.us",
        "subject": "صيدليات الجيزة",
        "participant_count": 42,
        "kind": "standalone",
        "parent": null,
    }]));

    let body = app.post("/api/groups/sync").acting_as(&user).await.assert_ok().json();

    assert_eq!(body["asked"], true);
    assert_eq!(body["on_session"], 1);
    assert_eq!(body["renamed"], 1, "one name changed: {body}");
    assert_eq!(body["written"], 1);
    assert_eq!(body["changes"][0]["kind"], "renamed");
    assert_eq!(body["changes"][0]["from"], "تداول الأدوية - الجيزة");
    assert_eq!(body["changes"][0]["to"], "صيدليات الجيزة");

    // The count is a count and the members are not there: the gateway never returns a roster, and a
    // screen must not be given a list it would render as one.
    assert_eq!(body["groups"][0]["participant_count"], 42);
    assert!(
        body["groups"][0].get("members").is_none(),
        "no roster in the answer: {body}"
    );

    assert_eq!(
        stored_name("120363000000000001@g.us").await.as_deref(),
        Some("صيدليات الجيزة")
    );
}

/// Running it twice changes nothing the second time.
///
/// This is the property a sync button needs. Red if the sync writes on every call - the second run
/// would report a rename that did not happen, and a name would be written on a schedule for no reason.
#[laravel::test]
async fn a_second_sync_changes_nothing(app: Application) {
    let user = signed_in().await;
    seed_chat("120363000000000002@g.us", Some("اسم قديم")).await;

    let groups = serde_json::json!([{
        "id": "120363000000000002@g.us",
        "subject": "اسم جديد",
        "participant_count": 7,
        "kind": "standalone",
        "parent": null,
    }]);

    let _gateway = gateway(groups);
    let first = app.post("/api/groups/sync").acting_as(&user).await.assert_ok().json();

    assert_eq!(first["renamed"], 1);
    assert_eq!(first["written"], 1);

    let second = app.post("/api/groups/sync").acting_as(&user).await.assert_ok().json();

    assert_eq!(second["renamed"], 0, "the second run renamed nothing: {second}");
    assert_eq!(second["written"], 0, "the second run wrote nothing: {second}");
    assert_eq!(second["unchanged"], 1);
    assert_eq!(second["changes"][0]["kind"], "unchanged");
    assert_eq!(
        stored_name("120363000000000002@g.us").await.as_deref(),
        Some("اسم جديد")
    );
}

/// A group the gateway has no name for keeps the name it has, and nothing is written.
///
/// Red if a null subject is written as an empty string: that is exactly what put an unnamed row at the
/// top of the offers list, and a group whose name is unknown must read as unknown rather than as blank.
#[laravel::test]
async fn a_group_the_gateway_has_no_name_for_keeps_the_one_it_has(app: Application) {
    let user = signed_in().await;
    seed_chat("120363000000000003@g.us", Some("اسم محفوظ")).await;

    let _gateway = gateway(serde_json::json!([{
        "id": "120363000000000003@g.us",
        "subject": null,
        "participant_count": null,
        "kind": "standalone",
        "parent": null,
    }]));

    let body = app.post("/api/groups/sync").acting_as(&user).await.assert_ok().json();

    assert_eq!(body["unknown_name"], 1, "counted as unknown: {body}");
    assert_eq!(body["renamed"], 0);
    assert_eq!(body["written"], 0);
    assert_eq!(body["changes"][0]["kind"], "name_unknown");
    assert_eq!(
        stored_name("120363000000000003@g.us").await.as_deref(),
        Some("اسم محفوظ"),
        "the stored name is untouched, not blanked"
    );
}

/// A group on the session with no messages here is reported, never inserted.
///
/// Red if the sync creates a chat row for it: a conversation this shop has not read would appear on
/// every screen as a group with nothing in it, which is the nameless-row defect from the other side.
#[laravel::test]
async fn a_group_on_the_session_with_no_messages_is_reported_not_inserted(app: Application) {
    let user = signed_in().await;
    seed_chat("120363000000000004@g.us", Some("مجموعة معروفة")).await;

    let _gateway = gateway(serde_json::json!([
        {
            "id": "120363000000000004@g.us",
            "subject": "مجموعة معروفة",
            "participant_count": 5,
            "kind": "standalone",
            "parent": null,
        },
        {
            "id": "120363000000000005@g.us",
            "subject": "مجموعة لم نقرأها",
            "participant_count": 9,
            "kind": "standalone",
            "parent": null,
        },
    ]));

    let body = app.post("/api/groups/sync").acting_as(&user).await.assert_ok().json();

    assert_eq!(body["on_session"], 2);
    assert_eq!(body["not_read_yet"], 1, "one group has no messages here: {body}");
    assert_eq!(body["unchanged"], 1);
    assert_eq!(body["groups"][1]["subject"], "مجموعة لم نقرأها");

    let chats: u64 = laravel::db::table("chats").count().await.unwrap();
    assert_eq!(chats, 1, "the sync added no chat row");
}

/// A gateway that does not answer is reported as that, and nothing is written.
#[laravel::test]
async fn a_gateway_that_does_not_answer_writes_nothing(app: Application) {
    let user = signed_in().await;
    seed_chat("120363000000000006@g.us", Some("اسم يبقى")).await;

    // No fake at all: the test environment's gateway address has nothing listening.
    let body = app.post("/api/groups/sync").acting_as(&user).await.assert_ok().json();

    assert_eq!(body["asked"], false, "{body}");
    assert!(body["reason"].as_str().is_some_and(|reason| !reason.trim().is_empty()));
    assert_eq!(
        stored_name("120363000000000006@g.us").await.as_deref(),
        Some("اسم يبقى")
    );
}
