use laravel::db::Transaction;

/// Every delivery whatsclaw sends, written before it is answered.
///
/// The point of the table is the answer: a 202 from the webhook means "this delivery is committed and
/// will be worked on", not "this delivery was read". Without a row there is nothing to go back to
/// when the process dies between the answer and the reading, and a message that was stored but never
/// read looks exactly like one that was.
///
/// `delivery_id` is unique because whatsclaw retries: the same delivery arriving twice is one row,
/// and the second answer says so instead of parsing the same post twice.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("webhook_inbox", |table| {
            table.id();
            table.string("delivery_id").unique();
            table.string("event");
            table.text("body");
            // stored -> processing -> done, or failed with a reason and an attempt count.
            table.string("state");
            table.integer("attempts").default(0);
            // Who is working on it and when they took it, so the sweep cannot pick up a delivery a
            // request is already holding: two readers of one post is a duplicate in the shop's data.
            // Epoch seconds, not a timestamp: the claim is compared against a cut-off in SQL, and a
            // number compares without parsing a zone. Nothing displays it.
            table.integer("claimed_at").nullable();
            table.string("claimed_by").nullable();
            table.integer("finished_at").nullable();
            table.text("error").nullable();
            table.timestamps();
        })
        .await
}
