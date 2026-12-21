use laravel::db::Transaction;

/// What the gateway last said about the session, and why.
///
/// One row per session id: the last status the gateway reported, the reason it gave when it dropped,
/// and when that was. It exists because the events were arriving and being thrown away -
/// `session.disconnected` was classified, logged, answered 202 and forgotten, so a shop whose session
/// dropped mid-morning read "connected" until a page reload happened to fail its probe. A probe can
/// only say what is true while it is running; this says what happened, and how long ago.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("session_states", |table| {
            table.id();
            // The gateway's own id for the session, so two sessions of the same shop do not overwrite
            // each other's truth.
            table.string("session_id").unique();
            table.string("status");
            // What the gateway said when it dropped. Null when it did not say, which is a different
            // fact from "it dropped for no reason" and is shown as such.
            table.string("reason").nullable();
            // `event` when the gateway told us, `probe` when we found it out by asking. The distinction
            // is what lets a probe correct a stored fact without pretending the gateway said so.
            table.string("source");
            table.timestamp("recorded_at");
            table.timestamps();
        })
        .await
}
