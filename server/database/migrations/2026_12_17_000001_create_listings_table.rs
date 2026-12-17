use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("listings", |table| {
            table.id();
            table.foreign_id("message_id").constrained().cascade_on_delete();
            table.string("kind");
            table.string("medication_name");
            table.string("quantity").nullable();
            table.decimal("price", 10, 2).nullable();
            table.small_integer("confidence");
            table.timestamps();

            table.index(["kind", "created_at"]);
        })
        .await
}
