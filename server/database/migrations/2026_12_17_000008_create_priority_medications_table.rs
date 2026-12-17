use laravel::db::Transaction;

/// The medications this shop prioritises, one row per master medication. `active_from` is nullable
/// on purpose: a medication that was always prioritised has no start date, and saying so is truer
/// than stamping the day someone typed it in.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("priority_medications", |table| {
            table.id();
            table.foreign_id("master_medication_id").unique().constrained().cascade_on_delete();
            table.timestamp("active_from").nullable();
            table.timestamps();
        })
        .await
}
