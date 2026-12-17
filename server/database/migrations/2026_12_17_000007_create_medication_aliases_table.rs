use laravel::db::Transaction;

/// One spelling of a master medication, unique across the table: an alias belongs to exactly one
/// master, so two masters can never claim the same words.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("medication_aliases", |table| {
            table.id();
            table.string("alias").unique();
            table.foreign_id("master_medication_id").constrained().cascade_on_delete();
            table.timestamps();
        })
        .await
}
