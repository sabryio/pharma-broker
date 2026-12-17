use laravel::db::Transaction;

/// What the matcher is worth: one row per factor it scores, and how much that factor can add.
///
/// The rows are inserted here rather than left empty, because a matcher with no weights scores
/// nothing. Editing a value is a screen's job; the schema only insists that a factor appears once.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("match_weights", |table| {
            table.id();
            table.string("factor").unique();
            table.integer("weight");
            table.string("description");
            table.timestamps();
        })
        .await?;

    let _inserted = tx
        .query(laravel::db::AssertSqlSafe(
        "insert into match_weights (factor, weight, description, created_at, updated_at) values
            ('same_medication', 80, 'the two sides resolve to the same medication', current_timestamp, current_timestamp),
            ('price_within_target', 20, 'the offer asks no more than the request will pay', current_timestamp, current_timestamp)",
        ))
        .statement()
        .await?;

    Ok(())
}
