use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("offers", |table| {
            table.id();
            table.foreign_id("message_id").constrained().cascade_on_delete();
            table.string("medication_name");
            table.string("concentration").nullable();
            table.string("status").default("active");
            table.small_integer("confidence");
            table.foreign_id("reading_id").nullable().references("message_readings").null_on_delete();
            table.timestamps();

            table.index(["status", "created_at"]);
            // One post is one offer, however many times the reader is dispatched for it.
            table.unique(["message_id"]);
        })
        .await
}
