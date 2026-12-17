use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("message_readings", |table| {
            table.id();
            table.foreign_id("message_id").constrained().cascade_on_delete();
            table.string("source");
            table.string("model").nullable();
            table.string("prompt_version");
            table.text("raw_output").nullable();
            table.string("kind").nullable();
            table.string("medication_name").nullable();
            table.string("quantity").nullable();
            table.decimal("price", 10, 2).nullable();
            table.string("expiry").nullable();
            table.small_integer("confidence").nullable();
            table.text("error").nullable();
            table.timestamps();

            table.index(["message_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .alter("offers", |table| {
            table.foreign_id("reading_id").nullable().references("message_readings").null_on_delete();
        })
        .await?;

    tx.schema()
        .alter("requests", |table| {
            table.foreign_id("reading_id").nullable().references("message_readings").null_on_delete();
        })
        .await
}
