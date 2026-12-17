use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("matches", |table| {
            table.id();
            table.foreign_id("offer_id").constrained().cascade_on_delete();
            table.foreign_id("request_id").constrained().cascade_on_delete();
            table.small_integer("score");
            table.string("status").default("pending");
            table.timestamp("reviewed_at").nullable();
            table.string("notes").nullable();
            table.timestamps();

            table.unique(["offer_id", "request_id"]);
            table.index(["status", "score"]);
        })
        .await
}
