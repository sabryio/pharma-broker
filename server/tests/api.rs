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
