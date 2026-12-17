use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn ai_health_names_the_absence_of_a_model(app: Application) {
    // The point of this screen: with no model configured the list can still read every message and
    // extract nothing, so "0 errors" is not health. Red if the state stops saying no_model when
    // AI_BASE_URL is unset, which is how the test environment runs.
    app.get("/api/ai/health")
        .await
        .assert_ok()
        .assert_json_path("state", "no_model")
        .assert_json_path("configured", false);
}

#[laravel::test]
async fn the_alias_route_answers_the_aliases_of_the_master_it_names(app: Application) {
    // Ids come from the server's own answers rather than being assumed: a test that hardcodes them
    // breaks the moment another case in this file creates a medication first.
    let first = app
        .post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين", "form": "اقراص" }).to_string())
        .await
        .assert_ok()
        .json()["id"]
        .as_i64()
        .unwrap();

    let second = app
        .post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك", "form": "كبسول" }).to_string())
        .await
        .assert_ok()
        .json()["id"]
        .as_i64()
        .unwrap();

    app.post("/api/medications/aliases")
        .header("content-type", "application/json")
        .body(json!({ "alias": "اوجمنتين 1جم", "master_medication_id": first }).to_string())
        .await
        .assert_ok();

    // Red if the route's parameter stops naming the model: the framework answers an empty page
    // rather than an error, which looks like data and is not. It also proves the route filters by
    // the master it names, since the second master has no aliases.
    app.get(format!("/api/medications/{first}/aliases"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.alias", "اوجمنتين 1جم");

    app.get(format!("/api/medications/{second}/aliases"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
}

#[laravel::test]
async fn renaming_a_master_keeps_its_spellings_and_refuses_a_name_already_taken(app: Application) {
    for name in ["اوجمنتين", "لوسك"] {
        app.post("/api/medications")
            .header("content-type", "application/json")
            .body(json!({ "name": name, "form": "اقراص" }).to_string())
            .await
            .assert_ok();
    }

    for (alias, master) in [("اوجمنتين 1جم", 1), ("لوسك شراب", 1)] {
        app.post("/api/medications/aliases")
            .header("content-type", "application/json")
            .body(json!({ "alias": alias, "master_medication_id": master }).to_string())
            .await
            .assert_ok();
    }

    // A curator types a name wrong on the first day. Renaming it keeps the spellings attached,
    // because they point at the master by id - red if a rename ever moves or drops them.
    app.patch("/api/medications/1")
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين 1جم", "form": "اقراص" }).to_string())
        .await
        .assert_ok()
        .assert_json_path("name", "اوجمنتين 1جم");

    app.get("/api/medications/1/aliases")
        .await
        .assert_ok()
        .assert_json_count_at("data", 2);

    // Red if the guards go: either rename would leave one string meaning two medications.
    app.patch("/api/medications/1")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك" }).to_string())
        .await
        .assert_status(409);

    // A spelling another master owns is refused by its own guard: master 1 is now named
    // "اوجمنتين 1جم", so "لوسك شراب" can only be refused for being an alias, not for being a name.
    app.patch("/api/medications/2")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك شراب" }).to_string())
        .await
        .assert_status(409);

    app.patch("/api/medications/99")
        .header("content-type", "application/json")
        .body(json!({ "name": "كونجستال" }).to_string())
        .await
        .assert_status(404);
}

#[laravel::test]
async fn a_prioritised_medication_is_prioritised_once_and_says_when_it_started(app: Application) {
    app.post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين", "form": "اقراص" }).to_string())
        .await
        .assert_ok();

    // No date means "from the beginning": the screen shows that rather than a made-up day.
    app.post("/api/priority-medications")
        .header("content-type", "application/json")
        .body(json!({ "master_medication_id": 1 }).to_string())
        .await
        .assert_ok()
        .assert_json_path("active_from", serde_json::Value::Null);

    app.post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك", "form": "كبسول" }).to_string())
        .await
        .assert_ok();

    app.post("/api/priority-medications")
        .header("content-type", "application/json")
        .body(json!({ "master_medication_id": 2, "active_from": "2026-12-01T00:00:00Z" }).to_string())
        .await
        .assert_ok();

    app.get("/api/priority-medications")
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
        .await
        .assert_status(409);

    app.post("/api/priority-medications")
        .header("content-type", "application/json")
        .body(json!({ "master_medication_id": 99 }).to_string())
        .await
        .assert_status(404);

    // Red if the route's parameter stops naming the model: the framework would answer an empty page
    // rather than an error, and the row would stay prioritised.
    app.delete("/api/priority-medications/1").await.assert_ok();

    app.get("/api/priority-medications")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);
}

#[laravel::test]
async fn a_weight_can_be_changed_and_a_value_outside_the_scale_is_refused(app: Application) {
    // The route's parameter is named for the model, which is the trap this catches: as {weight} the
    // framework answers "the route has no match_weight parameter" instead of updating anything.
    let weights = app.get("/api/weights").await.assert_ok().json();
    let first = weights["data"][0]["id"].as_i64().unwrap();

    app.patch(format!("/api/weights/{first}"))
        .header("content-type", "application/json")
        .body(json!({ "weight": 55 }).to_string())
        .await
        .assert_ok()
        .assert_json_path("weight", 55);

    // Red if the range check goes: a score could then be worth more than 100 or less than nothing.
    app.patch(format!("/api/weights/{first}"))
        .header("content-type", "application/json")
        .body(json!({ "weight": 140 }).to_string())
        .await
        .assert_status(422);

    app.get("/api/weights")
        .await
        .assert_ok()
        .assert_json_path("data.0.weight", 55);
}

#[laravel::test]
async fn each_list_narrows_by_its_own_statuses_and_refuses_another_lists(app: Application) {
    // A request is never `expired` and an offer is never `fulfilled`: the two enums differ, and a
    // filter that quietly accepts the other list's word would answer a page of nothing.
    app.get("/api/offers?status=active").await.assert_ok();
    app.get("/api/offers?status=expired").await.assert_ok();
    app.get("/api/offers?status=fulfilled").await.assert_status(422);

    app.get("/api/requests?status=active").await.assert_ok();
    app.get("/api/requests?status=fulfilled").await.assert_ok();
    app.get("/api/requests?status=expired").await.assert_status(422);

    // `all` narrows nothing, which is what the page asks for when no chip is chosen.
    app.get("/api/offers?status=all").await.assert_ok();
    app.get("/api/requests").await.assert_ok();
}
