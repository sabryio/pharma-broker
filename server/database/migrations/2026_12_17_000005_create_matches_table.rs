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
            // What the model was shown and what it answered, verbatim, beside the pairing it produced.
            // Not a score and not a cache: it is the record of the question and the answer, which is
            // what makes a decision reproducible by reading it. `asked` is the exact user message and
            // `answer` the raw reply, both kept before parsing, and together they are the only record
            // of what was read at the time - a reparse changes the reading underneath.
            table.text("asked").nullable();
            table.text("answer").nullable();
            table.string("model").nullable();
            table.string("prompt_version").nullable();
            table.timestamps();

            table.unique(["offer_id", "request_id"]);
            table.index(["status"]);
        })
        .await
}
