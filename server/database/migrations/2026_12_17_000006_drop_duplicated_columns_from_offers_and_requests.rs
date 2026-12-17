use laravel::db::Transaction;

/// `group_jid` and `sender_phone` lived on both listings and the message they came from, so the two
/// could disagree. They belong to the message, which every offer and request already points at.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("offers", |table| {
            table.drop_column("group_jid");
            table.drop_column("sender_phone");
        })
        .await?;

    tx.schema()
        .alter("requests", |table| {
            table.drop_column("group_jid");
            table.drop_column("sender_phone");
        })
        .await
}
