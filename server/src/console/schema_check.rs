use laravel::console::{Console, command};
use laravel::db::AssertSqlSafe;

/// The fingerprint of the migrations this binary was built from. Computed in `build.rs` over the
/// names and the bytes of every migration source, so editing a baseline changes it even though the
/// version list does not.
pub const FINGERPRINT: &str = env!("MIGRATION_FINGERPRINT");

/// Whether a database was built from the tree in front of it.
///
/// Editing a baseline migration is this project's way of changing a table, and on a database that
/// already exists the edit is invisible: same versions, different sources, `migrate` reports success
/// and the old schema stays. This command is what says so out loud.
#[command("schema:check")]
pub async fn schema_check(console: &mut Console) -> laravel::Result<()> {
    laravel::db::transaction(async |tx| {
        tx.query(AssertSqlSafe(
            "create table if not exists schema_fingerprints (
                id integer primary key,
                fingerprint varchar not null,
                recorded_at datetime not null
            )"
            .to_owned(),
        ))
        .statement()
        .await?;

        Ok(())
    })
    .await?;

    let recorded: Option<String> = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(AssertSqlSafe(
                "select fingerprint from schema_fingerprints order by id desc limit 1".to_owned(),
            ))
            .select()
            .await?;

        rows.first().map(|row| row.try_get::<String>("fingerprint")).transpose()
    })
    .await?;

    match recorded {
        Some(seen) if seen == FINGERPRINT => {
            console.info(format!("schema matches this build ({FINGERPRINT})"));

            Ok(())
        }
        Some(seen) => {
            // The one case that matters, and the one that used to be silent: same versions, different
            // sources, old schema. Nothing is dropped here - the person is told, because a command
            // that recreates a database on its own is a command nobody dares run.
            console.error(format!(
                "the database was built from different migration sources: it records {seen}, this \
                 build is {FINGERPRINT}. An edited baseline is invisible to the version list, so the \
                 schema here is the old one. Recreate the database (drop it and run `migrate`), then \
                 run `schema:check` again."
            ));

            Err(laravel::Error::from(std::io::Error::other(
                "the schema does not match this build",
            )))
        }
        None => {
            // A database that predates this check records no fingerprint. That is not the same thing
            // as a different one, and the log says which it is.
            console.warn(
                "this database records no schema fingerprint (it was created before this check \
                 existed). Nothing is wrong; recording this build's fingerprint now. If the schema \
                 looks stale, recreate the database instead.",
            );

            laravel::db::transaction(async |tx| {
                tx.query(AssertSqlSafe(
                    "insert into schema_fingerprints (fingerprint, recorded_at) values (?, ?)".to_owned(),
                ))
                .bind(FINGERPRINT)
                .bind(laravel::now().timestamp())
                .statement()
                .await?;

                Ok(())
            })
            .await?;

            Ok(())
        }
    }
}
