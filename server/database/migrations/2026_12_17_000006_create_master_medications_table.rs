use laravel::db::Transaction;

/// The canonical medication a message's words are matched to. `name` is what the shop calls it;
/// the aliases that point here are the spellings the posts use.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("master_medications", |table| {
            table.id();
            table.string("name").unique();
            table.string("form").nullable();
            table.timestamps();
        })
        .await
}
