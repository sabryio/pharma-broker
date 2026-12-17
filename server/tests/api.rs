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
    app.post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "اوجمنتين", "form": "اقراص" }).to_string())
        .await
        .assert_ok();

    app.post("/api/medications")
        .header("content-type", "application/json")
        .body(json!({ "name": "لوسك", "form": "كبسول" }).to_string())
        .await
        .assert_ok();

    for (alias, master) in [("اوجمنتين 1جم", 1), ("لوسك شراب", 1)] {
        app.post("/api/medications/aliases")
            .header("content-type", "application/json")
            .body(json!({ "alias": alias, "master_medication_id": master }).to_string())
            .await
            .assert_ok();
    }

    // Red if the route's parameter stops naming the model: the framework answers an empty page
    // rather than an error, which looks like data and is not. It also proves the route filters by
    // the master it names, since the second master has no aliases.
    app.get("/api/medications/1/aliases")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.alias", "اوجمنتين 1جم");

    app.get("/api/medications/2/aliases")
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
