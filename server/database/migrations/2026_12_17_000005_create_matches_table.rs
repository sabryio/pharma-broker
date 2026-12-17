use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("matches", |table| {
            table.id();
            table.foreign_id("offer_id").constrained().cascade_on_delete();
            table.foreign_id("request_id").constrained().cascade_on_delete();
            // Why these two belong together, in the words of the post. What a shop reads on the
            // screen instead of a score nobody can explain.
            table.string("reason").nullable();
            // What was agreed with the person he actually spoke to, set by hand after contact. One
            // post can end in several conversations at different prices, so this is the match's
            // number and not the post's.
            table.decimal("agreed_price", 10, 2).nullable();
            table.string("status").default("pending");
            table.timestamp("reviewed_at").nullable();
            table.string("notes").nullable();
            table.timestamps();

            table.unique(["offer_id", "request_id"]);
            table.index(["status"]);
        })
        .await
}
