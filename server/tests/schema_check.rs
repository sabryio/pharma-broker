use laravel::db::AssertSqlSafe;
use laravel::testing::prelude::*;

/// The fingerprint the command recorded, read back from the row it wrote.
///
/// Read rather than imported so the test checks the value that reached the database instead of the
/// constant the binary happens to hold - a command that recorded the wrong string would still pass a
/// comparison against its own constant.
async fn recorded() -> String {
    laravel::db::transaction(async |tx| {
        let rows = tx
            .query(AssertSqlSafe("select fingerprint from schema_fingerprints".to_owned()))
            .select()
            .await?;

        rows.first().map(|row| row.try_get::<String>("fingerprint")).transpose()
    })
    .await
    .unwrap()
    .expect("the command should have recorded a fingerprint")
}

/// A brand-new database records this build's fingerprint and says so, then matches on the next run.
///
/// The first run of every new install takes this branch, and it is the one that must never fail:
/// a false failure here means the compose's migrate service never comes up on a fresh volume. Red if
/// the "no row" case is folded into the "different row" case, which is the mistake worth catching.
#[laravel::test]
async fn a_database_with_no_fingerprint_records_one_and_passes(app: Application) {
    // Every console line lands on stderr in this harness, which is also where a container collects
    // them, so the assertions read there.
    app.command("schema:check")
        .await
        .assert_successful()
        .assert_error_output_contains("records no schema fingerprint");

    let build = recorded().await;
    assert_eq!(build.len(), 16, "the fingerprint is a 16-character hash: {build}");

    app.command("schema:check")
        .await
        .assert_successful()
        .assert_error_output_contains("schema matches this build")
        .assert_error_output_contains(&build);
}

/// A database built from different sources fails the command.
///
/// The exit code is the contract: the container's one-shot migrate service chains `migrate &&
/// schema:check`, so a nonzero exit is what stops the server from starting on a stale schema. A
/// refactor that returned Ok here would leave every other check in this suite passing while the
/// feature did nothing, which is why this case asserts the code and not only the wording.
#[laravel::test]
async fn a_database_built_from_other_sources_exits_nonzero(app: Application) {
    app.command("schema:check").await.assert_successful();
    let build = recorded().await;

    laravel::db::transaction(async |tx| {
        tx.query(AssertSqlSafe(
            "update schema_fingerprints set fingerprint = '0000000000000000'".to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await
    .unwrap();

    // Both hashes named, because "the schema is stale" without them leaves the person guessing which
    // side moved; the whole sentence is not asserted, only the two values it compares.
    app.command("schema:check")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("0000000000000000")
        .assert_error_output_contains(&build);
}
