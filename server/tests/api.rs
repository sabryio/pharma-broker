use laravel::testing::prelude::*;

use app::models::User;

/// A signed-in person: every /api route answers 401 without one, which is what makes the guard real.
async fn signed_in() -> User {
    User::factory().create().await.unwrap()
}

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    let user = signed_in().await;
    app.get("/api/version")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

/// A queued reading that has waited too long means nothing is draining the queue.
///
/// The worker leaves no heartbeat, so the signal is the jobs themselves: this case puts a reading on
/// the queue and ages it past the two-minute rule, and the health screen has to say so. Red if the
/// rule is dropped - every screen would look healthy while nothing is read, which is exactly what a
/// person registering a webhook hits.
#[laravel::test]
async fn health_says_the_queue_is_not_being_drained(app: Application) {
    let user = signed_in().await;

    app.get("/api/ai/health")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("queue.stalled", false)
        .assert_json_path("queue.pending", 0);

    laravel::db::transaction(async |tx| {
        tx.query(laravel::db::AssertSqlSafe(
            "insert into jobs (queue, payload, attempts, available_at, created_at) \
             values ('default', '{}', 0, '2026-12-17T11:00:00Z', '2026-12-17T11:00:00Z')"
                .to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    app.get("/api/ai/health")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("queue.pending", 1)
        .assert_json_path("queue.stalled", true);
}

#[laravel::test]
async fn ai_health_names_the_model_the_server_is_configured_with(app: Application) {
    let user = signed_in().await;
    // The harness always configures a model now, because the reader has no rules behind it to fall
    // back on. The `no_model` state still exists in the handler for a server started without one, but
    // it is no longer reachable from here - a gap worth knowing rather than papering over.
    app.get("/api/ai/health")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("configured", true)
        .assert_json_path("model", "test-model");
}

#[laravel::test]
async fn the_alias_route_answers_the_aliases_of_the_master_it_names(app: Application) {
    let user = signed_in().await;
    // Ids come from the server's own answers rather than being assumed: a test that hardcodes them
    // breaks the moment another case in this file creates a medication first.
    let first = app
        .post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين", "form": "اقراص" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok()
        .json()["id"]
        .as_i64()
        .unwrap();

    let second = app
        .post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك", "form": "كبسول" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok()
        .json()["id"]
        .as_i64()
        .unwrap();

    app.post("/api/medications/aliases")
        .header("content-type", "application/json")
        .body(json!({ "alias": "اوجمنتين 1جم", "master_medication_id": first }).to_string())
        .acting_as(&user)
        .await
        .assert_ok();

    // Red if the route's parameter stops naming the model: the framework answers an empty page
    // rather than an error, which looks like data and is not. It also proves the route filters by
    // the master it names, since the second master has no aliases.
    app.get(format!("/api/medications/{first}/aliases"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.alias", "اوجمنتين 1جم");

    app.get(format!("/api/medications/{second}/aliases"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
}

#[laravel::test]
async fn renaming_a_master_keeps_its_spellings_and_refuses_a_name_already_taken(app: Application) {
    let user = signed_in().await;
    for name in ["اوجمنتين", "لوسك"] {
        app.post("/api/medications")
            .header("content-type", "application/json")
            .body(json!({ "name": name, "form": "اقراص" }).to_string())
            .acting_as(&user)
            .await
            .assert_ok();
    }

    for (alias, master) in [("اوجمنتين 1جم", 1), ("لوسك شراب", 1)] {
        app.post("/api/medications/aliases")
            .header("content-type", "application/json")
            .body(json!({ "alias": alias, "master_medication_id": master }).to_string())
            .acting_as(&user)
            .await
            .assert_ok();
    }

    // A curator types a name wrong on the first day. Renaming it keeps the spellings attached,
    // because they point at the master by id - red if a rename ever moves or drops them.
    app.patch("/api/medications/1")
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين 1جم", "form": "اقراص" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("name", "اوجمنتين 1جم");

    app.get("/api/medications/1/aliases")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2);

    // Red if the guards go: either rename would leave one string meaning two medications.
    app.patch("/api/medications/1")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك" }).to_string())
        .acting_as(&user)
        .await
        .assert_status(409);

    // A spelling another master owns is refused by its own guard: master 1 is now named
    // "اوجمنتين 1جم", so "لوسك شراب" can only be refused for being an alias, not for being a name.
    app.patch("/api/medications/2")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك شراب" }).to_string())
        .acting_as(&user)
        .await
        .assert_status(409);

    app.patch("/api/medications/99")
        .header("content-type", "application/json")
        .body(json!({ "name": "كونجستال" }).to_string())
        .acting_as(&user)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn a_prioritised_medication_is_prioritised_once_and_says_when_it_started(app: Application) {
    let user = signed_in().await;
    app.post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين", "form": "اقراص" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok();

    // No date means "from the beginning": the screen shows that rather than a made-up day.
    app.post("/api/priority-medications")
        .header("content-type", "application/json")
        .body(json!({ "master_medication_id": 1 }).to_string())
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("active_from", serde_json::Value::Null);

    app.post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك", "form": "كبسول" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok();

    app.post("/api/priority-medications")
        .header("content-type", "application/json")
        .body(json!({ "master_medication_id": 2, "active_from": "2026-12-01T00:00:00Z" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok();

    app.get("/api/priority-medications")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2)
        .assert_json_path("data.0.name", "لوسك")
        .assert_json_path("data.0.form", "كبسول");

    // Red if the duplicate guard goes: the same medication would be prioritised twice and the page
    // would list it twice.
    app.post("/api/priority-medications")
        .header("content-type", "application/json")
        .body(json!({ "master_medication_id": 1 }).to_string())
        .acting_as(&user)
        .await
        .assert_status(409);

    app.post("/api/priority-medications")
        .header("content-type", "application/json")
        .body(json!({ "master_medication_id": 99 }).to_string())
        .acting_as(&user)
        .await
        .assert_status(404);

    // Red if the route's parameter stops naming the model: the framework would answer an empty page
    // rather than an error, and the row would stay prioritised.
    app.delete("/api/priority-medications/1")
        .acting_as(&user)
        .await
        .assert_ok();

    app.get("/api/priority-medications")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);
}

#[laravel::test]
async fn each_list_narrows_by_its_own_statuses_and_refuses_another_lists(app: Application) {
    let user = signed_in().await;
    // A request is never `expired` and an offer is never `fulfilled`: the two enums differ, and a
    // filter that quietly accepts the other list's word would answer a page of nothing.
    app.get("/api/offers?status=active").acting_as(&user).await.assert_ok();
    app.get("/api/offers?status=expired").acting_as(&user).await.assert_ok();
    app.get("/api/offers?status=fulfilled")
        .acting_as(&user)
        .await
        .assert_status(422);

    app.get("/api/requests?status=active")
        .acting_as(&user)
        .await
        .assert_ok();
    app.get("/api/requests?status=fulfilled")
        .acting_as(&user)
        .await
        .assert_ok();
    app.get("/api/requests?status=expired")
        .acting_as(&user)
        .await
        .assert_status(422);

    // `all` narrows nothing, which is what the page asks for when no chip is chosen.
    app.get("/api/offers?status=all").acting_as(&user).await.assert_ok();
    app.get("/api/requests").acting_as(&user).await.assert_ok();
}

/// Every path the app declares, read from the contract rather than from a list kept by hand.
fn declared_api_routes() -> Vec<(String, String)> {
    const CONTRACT: &str = include_str!("../../frontend/contract/src/contract.ts");

    CONTRACT
        .lines()
        .filter(|line| line.contains("path: '/api/"))
        .filter_map(|line| {
            let method = line.split("method: '").nth(1)?.split('\'').next()?.to_owned();
            let path = line.split("path: '").nth(1)?.split('\'').next()?.to_owned();

            Some((method, path))
        })
        .collect()
}

#[laravel::test]
async fn every_api_route_answers_401_without_a_session(app: Application) {
    let routes = declared_api_routes();

    // A guard over an empty set would be green and meaningless.
    assert!(routes.len() >= 20, "the contract declares only {} routes", routes.len());

    let mut unguarded = Vec::new();

    for (method, path) in routes {
        // A path parameter becomes a plausible id; the guard answers before the route ever looks.
        let url = path
            .split('/')
            .map(|segment| if segment.starts_with('{') { "1" } else { segment })
            .collect::<Vec<_>>()
            .join("/");

        // A browser that expects JSON gets 401; a browser that does not gets sent to the login page.
        // The app's own client always asks for JSON, so that is the case worth pinning.
        let response = match method.as_str() {
            "GET" => app.get(url.as_str()).header("accept", "application/json").await,
            "POST" => app.post(url.as_str()).header("accept", "application/json").await,
            "PATCH" => app.patch(url.as_str()).header("accept", "application/json").await,
            "DELETE" => app.delete(url.as_str()).header("accept", "application/json").await,
            other => panic!("the contract declares {other} {url}, which this test does not call"),
        };

        if response.status() != 401 {
            unguarded.push(format!("{method} {url} answered {}", response.status()));
        }
    }

    assert!(
        unguarded.is_empty(),
        "these routes answer without a session: {unguarded:#?}"
    );
}

/// The (method, path) pairs a routes file registers, read from its source.
///
/// A registration can wrap onto several lines (the priority-medication delete does), so this scans
/// whole segments rather than single lines - and the case below pins that, because a simplification
/// back to line scanning would quietly stop seeing those routes.
fn registered_routes_in(source: &str) -> Vec<(String, String)> {
    source
        .split("route.")
        .skip(1)
        .filter_map(|segment| {
            let method = ["get", "post", "patch", "delete"]
                .into_iter()
                .find(|verb| segment.starts_with(&format!("{verb}(")))?;
            let path = segment.split('"').nth(1)?.to_owned();

            Some((method.to_uppercase(), path))
        })
        .collect()
}

#[laravel::test]
async fn the_server_registers_exactly_the_routes_the_contract_declares(_app: Application) {
    // The framework keeps its route table private, so a test cannot walk the router. This compares
    // the two declarations instead, as SETS rather than counts: two counts can match while a route is
    // swapped for another, and the case that matters is a route registered on the server that nobody
    // declared - it would be invisible to the 401 sweep above, which walks the contract.
    let mut registered = registered_routes_in(include_str!("../src/routes/api.rs"));
    let mut declared: Vec<(String, String)> = declared_api_routes()
        .into_iter()
        .map(|(method, path)| (method, path.trim_start_matches("/api").to_owned()))
        .collect();

    registered.sort();
    declared.sort();

    assert_eq!(registered, declared);
}

#[laravel::test]
async fn a_wrong_password_and_an_unknown_address_answer_the_same_thing(app: Application) {
    User::factory().create().await.unwrap();

    // The point is not that the two differ - it is that they do not. A login that says "no such
    // user" tells an attacker which addresses exist; one that says "wrong password" tells them the
    // account is real. This case fails if either answer ever starts distinguishing them.
    let known = app
        .post("/login")
        .header("content-type", "application/x-www-form-urlencoded")
        .body("email=someone@example.com&password=wrong".to_owned())
        .await;

    let unknown = app
        .post("/login")
        .header("content-type", "application/x-www-form-urlencoded")
        .body("email=nobody@example.com&password=wrong".to_owned())
        .await;

    assert_eq!(
        known.status(),
        unknown.status(),
        "the two failures answer different statuses"
    );
    assert_eq!(known.text(), unknown.text(), "the two failures answer different bodies");
    assert_eq!(
        known.header("location"),
        unknown.header("location"),
        "the two failures send the browser to different places"
    );
}

/// A refused attempt carries a reason, and the page renders it.
///
/// Red if `show()` goes back to passing a hardcoded empty `error`: the template's branch then never
/// renders and a wrong password returns a blank form, which reads as a broken page rather than a
/// refused password. The message is the framework's, on the email field, and it is the same words for
/// a wrong password and for an address that does not exist - this page must not become the place
/// where that difference leaks.
#[laravel::test]
async fn a_refused_attempt_carries_a_reason_the_page_can_render(app: Application) {
    User::factory().create().await.unwrap();

    for address in ["someone@example.com", "nobody@example.com"] {
        let refused = app
            .post("/login")
            .header("content-type", "application/x-www-form-urlencoded")
            .body(format!("email={address}&password=wrong"))
            .await;

        refused.assert_status(302);

        let flashed = refused
            .session("errors")
            .and_then(|forms| forms.get("default"))
            .and_then(|fields| fields.get("email"))
            .cloned()
            .unwrap_or_default();

        assert_eq!(
            flashed,
            json!(["These credentials do not match our records."]),
            "the refusal flashed nothing the page can show for {address}"
        );

        // The page itself, with that message in the session, renders it: this is the branch that was
        // unreachable while `show()` passed an empty string.
        let page = app
            .get("/login")
            .with_session(
                json!({ "errors": { "default": { "email": ["These credentials do not match our records."] } } }),
            )
            .await;

        page.assert_ok();

        let text = page.text();

        assert!(
            text.contains("These credentials do not match our records."),
            "the page did not render the reason for {address}"
        );
    }
}

/// The login page is English, and it stays English.
///
/// Red if the page goes back to Arabic copy: Sabry's ruling on 17 December was English throughout,
/// and this page is the first thing anyone sees, so it is the one place a half-switch shows.
#[laravel::test]
async fn the_login_page_is_english(app: Application) {
    let page = app.get("/login").await;
    page.assert_ok();

    let text = page.text();

    assert!(
        text.contains("lang=\"en\""),
        "the page does not declare English: {text}"
    );
    assert!(!text.contains("dir=\"rtl\""), "the page is still right-to-left");

    let arabic = text
        .chars()
        .find(|character| ('\u{0600}'..='\u{06FF}').contains(character));

    assert!(arabic.is_none(), "the page still carries Arabic: {arabic:?}");
}

#[test]
fn the_route_scan_sees_a_registration_written_across_lines() {
    // Red if the scan goes back to reading line by line: this registration puts the path on its own
    // line, exactly like the priority-medication delete, and a line scan loses it - which is how the
    // set comparison first disagreed with itself.
    let source = r#"
    route.get("/short", handler);
    route.delete(
        "/wrapped/{thing}",
        handler,
    );
"#;

    let found = registered_routes_in(source);

    assert_eq!(
        found,
        vec![
            ("GET".to_owned(), "/short".to_owned()),
            ("DELETE".to_owned(), "/wrapped/{thing}".to_owned()),
        ]
    );
}

/// Every column that stores a moment carries its zone.
///
/// `current_timestamp` writes a zone-less "2026-12-17 16:38:17", and a browser reads that as local
/// time - so a decision or a rename made at 18:38 in Cairo showed as 16:38. This case walks the
/// columns the app writes through its own routes and asserts each stored text ends with `Z` or
/// `+00:00`. Red if any of them goes back to `current_timestamp`.
#[laravel::test]
async fn every_stored_moment_carries_its_zone(app: Application) {
    let user = signed_in().await;

    fn carries_a_zone(value: &str) -> bool {
        value.ends_with('Z') || value.contains("+00:00")
    }

    let master = app
        .post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين", "form": "اقراص" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok()
        .json()["id"]
        .as_i64()
        .unwrap();

    // curation: a rename touches master_medications.updated_at
    app.patch(format!("/api/medications/{master}").as_str())
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين 1جم", "form": "اقراص" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok();

    let renamed_at: Option<String> = laravel::db::table("master_medications")
        .filter(laravel::db::col("id").eq(master))
        .value("updated_at")
        .await
        .unwrap();

    let renamed_at = renamed_at.expect("updated_at");

    assert!(
        carries_a_zone(&renamed_at),
        "master_medications.updated_at carries no zone: {renamed_at}"
    );

    // priority medications: the insert writes both columns
    app.post("/api/priority-medications")
        .header("content-type", "application/json")
        .body(json!({ "master_medication_id": master }).to_string())
        .acting_as(&user)
        .await
        .assert_ok();

    for column in ["created_at", "updated_at"] {
        let stored: Option<String> = laravel::db::table("priority_medications").value(column).await.unwrap();

        let stored = stored.expect(column);

        assert!(
            carries_a_zone(&stored),
            "priority_medications.{column} carries no zone: {stored}"
        );
    }
}
/// The dashboard's counts come from the tables the lists read.
///
/// Red if a card starts counting something else: the medication just created has to appear in the
/// count, and an empty shop has to answer zeros rather than nothing.
#[laravel::test]
async fn the_stats_route_counts_what_the_lists_hold(app: Application) {
    let user = signed_in().await;

    app.get("/api/stats")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("medications", 0)
        .assert_json_path("offers", 0)
        .assert_json_path("messages", 0)
        .assert_json_path("matches_pending", 0);

    app.post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين", "form": "اقراص" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok();

    app.get("/api/stats")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("medications", 1);
}

/// The dashboard's series is fourteen days, in the zone it is handed, ending today there.
///
/// Red if the bucketing moves to a SQL date function (which would be SQLite-only or Postgres-only),
/// if the window drifts off fourteen days, or if the last bucket stops being today in the shop's
/// zone - the failure that would put a Cairo evening's offers on tomorrow's row.
#[laravel::test]
async fn the_dashboard_series_covers_fourteen_days_in_the_zone_it_is_given(app: Application) {
    let user = signed_in().await;

    let body = app
        .get("/api/stats?tz=Africa/Cairo")
        .acting_as(&user)
        .await
        .assert_ok()
        .json();

    let days = body["series"]["days"].as_array().expect("series.days").clone();

    assert_eq!(days.len(), 14, "the window is not fourteen days");

    let today = laravel::now().in_tz("Africa/Cairo").unwrap().date().to_string();

    assert_eq!(
        days[13]["date"].as_str().unwrap(),
        today,
        "the last bucket is not today in Cairo"
    );

    // Days ascend and no two are the same: a bucket keyed by the wrong zone would collapse two days
    // into one and leave another empty.
    let dates: Vec<&str> = days.iter().map(|day| day["date"].as_str().unwrap()).collect();

    for pair in dates.windows(2) {
        assert!(pair[0] < pair[1], "the days are not ascending: {pair:?}");
    }

    // The shop holds nothing in this test, so every bucket is a zero rather than a missing key.
    for day in &days {
        assert_eq!(day["offers"].as_i64().unwrap(), 0);
        assert_eq!(day["requests"].as_i64().unwrap(), 0);
    }
}

/// The health probe answers without a session and says whether the database is reachable.
///
/// Red if the route is removed or moved behind the session guard: a container healthcheck has no
/// cookie, so it would read a 401 as "the server is broken" and never start nginx.
#[laravel::test]
async fn health_answers_without_a_session(app: Application) {
    app.get("/health")
        .await
        .assert_ok()
        .assert_json_path("status", "ok")
        .assert_json_path("database", "ok");
}

/// One message's posts can be asked for on their own, and a filter that is not a number is refused.
///
/// The raw-messages screen opens a post and asks what was read out of it. Red if the filter is
/// dropped - the dialog then shows every post in the shop under a heading that says one message - or
/// if a bad value is quietly ignored instead of answering 422.
#[laravel::test]
async fn the_offers_and_requests_lists_narrow_to_one_message(app: Application) {
    let user = signed_in().await;

    let (first, second) = laravel::db::transaction(async |tx| {
        use laravel::db::AssertSqlSafe;

        for jid in ["201000000001@s.whatsapp.net", "201000000002@s.whatsapp.net"] {
            tx.query(AssertSqlSafe(
                "insert into chats (jid, kind, name, created_at, updated_at) \
                 values (?, 'direct', null, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                    .to_owned(),
            ))
            .bind(jid.to_owned())
            .statement()
            .await?;
        }

        for (peer, body) in [("201000000001", "متوفر اوجمنتين"), ("201000000002", "محتاج لوسك")] {
            tx.query(AssertSqlSafe(
                "insert into messages (external_id, direction, peer, chat, kind, body, created_at, updated_at) \
                 values (?, 'inbound', ?, 'direct', 'text', ?, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                    .to_owned(),
            ))
            .bind(format!("{peer}-msg"))
            .bind(peer.to_owned())
            .bind(body.to_owned())
            .statement()
            .await?;
        }

        let rows = tx
            .query(AssertSqlSafe("select id from messages order by id".to_owned()))
            .select()
            .await?;

        let ids: Vec<i64> = rows
            .iter()
            .map(|row| row.try_get::<i64>("id"))
            .collect::<laravel::Result<Vec<_>>>()?;

        for (index, id) in ids.iter().enumerate() {
            tx.query(AssertSqlSafe(
                "insert into offers (message_id, medication_name, status, confidence, created_at, updated_at) \
                 values (?, ?, 'active', 90, '2026-12-17T12:00:00Z', '2026-12-17T12:00:00Z')"
                    .to_owned(),
            ))
            .bind(*id)
            .bind(format!("دوا {}", index + 1))
            .statement()
            .await?;
        }

        Ok((ids.first().copied().unwrap_or(0), ids.last().copied().unwrap_or(0)))
    })
    .await
    .unwrap();

    app.get(format!("/api/offers?message_id={first}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.message_id", first);

    app.get(format!("/api/requests?message_id={second}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);

    app.get("/api/offers?message_id=not-a-number")
        .acting_as(&user)
        .await
        .assert_status(422);
}

/// The session answer carries two facts, and the reply gate needs both.
///
/// `whatsclaw_configured` says a gateway is set up; `whatsclaw_status` says whether its session can
/// send right now. Red if the second field disappears - the gate would fall back to the first alone,
/// which is how a dropped session came to offer replies it could not send.
#[laravel::test]
async fn the_session_answer_carries_the_gateways_own_status(app: Application) {
    let user = signed_in().await;

    let response = app.get("/api/session").acting_as(&user).await;

    response.assert_ok().assert_json_path("whatsclaw_configured", true);

    // The test environment has a gateway configured but nothing listening, so the probe fails and the
    // status is "unreachable" - a fact of its own, not a guess at disconnected.
    response.assert_json_path("whatsclaw_status", "unreachable");
}

/// A probe with nothing stored answers the screen and writes nothing.
///
/// The correction rule needs a row to correct. Without that, the handler's branch had no session id to
/// key on and fell back to the empty string, so a screen that asked before any event had arrived left a
/// row whose `session_id` is "" - a fact no event can ever match, that no screen can find, and that the
/// next real event would not overwrite because it keys on its own id. Red before the rule refused: this
/// case counts one row, keyed on nothing.
#[laravel::test]
async fn a_probe_with_nothing_stored_writes_no_row(app: Application) {
    let _gateway = laravel::http::client::fake().with(
        "*api/status*",
        json!({ "session_id": "sess_9", "status": "connected", "phone": "+201000000000" }),
    );

    let user = signed_in().await;
    let body = app.get("/api/session").acting_as(&user).await.assert_ok().json();

    // The screen still gets the answer: the probe is the present whether or not anything is stored.
    assert_eq!(body["whatsclaw_status"], "connected");
    assert_eq!(body["whatsclaw_source"], "probe");

    let rows: u64 = laravel::db::table("session_states").count().await.unwrap();
    let stored: Option<String> = laravel::db::table("session_states").value("session_id").await.unwrap();

    assert_eq!(
        rows, 0,
        "a probe with nothing stored wrote a row to correct, keyed on {stored:?}"
    );
}

/// A created row's timestamp reaches the browser with its zone on it.
///
/// What this pins is the wire, not the write, and the difference is worth stating. SQLite stores these
/// columns as zone-less text ("2026-12-21 11:52:53", UTC), and that is the driver's business: every
/// read goes through the model's timestamp type, which reads the text as UTC and hands the browser
/// `...Z`. So nothing on a screen is two hours early today, and the row that reaches a person carries
/// a zone. What would break is a column or model field that became a plain string - the way
/// `audit_events` stores its own `created_at`, deliberately, because that one is written as a string
/// with its zone - and this case fails the moment a created row starts arriving as one.
#[laravel::test]
async fn a_created_row_hands_the_browser_a_timestamp_with_its_zone(app: Application) {
    let user = signed_in().await;

    app.post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك", "form": "كبسول" }).to_string())
        .acting_as(&user)
        .await
        .assert_ok();

    let body = app.get("/api/medications").acting_as(&user).await.assert_ok().json();
    let created = body["data"][0]["created_at"].as_str().expect("a created_at on the row");

    assert!(
        created.ends_with('Z') || created.contains("+00:00") || created.contains("-00:00"),
        "created_at reached the browser without a zone: {created}"
    );
}
