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
            // Nullable because a failed reading has no name: the row records the attempt and what the
            // model answered, and the absence of a name is the point of it.
            table.string("medication_name").nullable();
            table.string("concentration").nullable().nullable();
            // What the post stated about how many, in what, at what price and expiring when, plus the
            // words each value was taken from. Nullable all the way through, because the post may
            // state none of them: a reading of a post with no price has no price, and an empty string
            // here would be a price the shop wrote and left blank, which nothing downstream could
            // tell from a value the model never found.
            table.string("quantity").nullable();
            table.string("unit").nullable();
            table.string("price").nullable();
            table.string("expiry").nullable();
            table.string("quantity_text").nullable();
            table.string("unit_text").nullable();
            table.string("price_text").nullable();
            table.string("expiry_text").nullable();
            table.small_integer("confidence").nullable();
            table.text("error").nullable();
            table.timestamps();

            table.index(["message_id", "created_at"]);
            // A post is read once. Two dispatches that both find no reading can still both insert
            // one, so the rule is the table's: the second insert fails rather than writing a second
            // reading, and a second reading is a second model call and a second offer.
            table.unique(["message_id"]);
        })
        .await
}
