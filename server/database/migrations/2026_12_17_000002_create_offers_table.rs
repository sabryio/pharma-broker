use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("offers", |table| {
            table.id();
            table.foreign_id("message_id").constrained().cascade_on_delete();
            table.string("medication_name");
            table.string("quantity").nullable();
            table.decimal("price", 10, 2).nullable();
            table.string("expiry").nullable();
            table.string("status").default("active");
            table.small_integer("confidence");
            table.string("group_jid");
            table.string("sender_phone").nullable();
            table.timestamps();

            table.index(["status", "created_at"]);
            table.index("medication_name");
        })
        .await
}
