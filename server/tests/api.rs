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

    app.post("/api/medications/aliases")
        .header("content-type", "application/json")
        .body(json!({ "alias": "اوجمنتين 1جم", "master_medication_id": 1 }).to_string())
        .await
        .assert_ok();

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
