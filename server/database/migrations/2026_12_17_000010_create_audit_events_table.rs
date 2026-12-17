use laravel::db::Transaction;

/// What a person did in this app, and to what. One row per decision worth being able to explain
/// later: who confirmed or rejected a match, what they said, and when.
///
/// `actor_id` is nullable because a decision can be made by the system - a scheduled run, say - and
/// inventing a user for that would be a lie the audit trail could never take back.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_events", |table| {
            table.id();
            // Named explicitly: `constrained()` would pluralise "actor" into an `actors` table, and the
            // person who made the decision lives in `users`.
            table
                .foreign_id("actor_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("action");
            table.string("subject_type");
            table.foreign_id("subject_id");
            table.text("detail").nullable();
            table.timestamps();
        })
        .await
}
