use laravel::db::Transaction;

/// `session_key` is constant while there is one linked number and nothing reads it; it returns with
/// the second session, together with the reader that shows which number received a post. The
/// medication_name indexes wait for the search that would use them.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("messages", |table| {
            table.drop_column("session_key");
        })
        .await?;

    tx.schema()
        .alter("offers", |table| {
            table.drop_index("offers_medication_name_index");
        })
        .await?;

    tx.schema()
        .alter("requests", |table| {
            table.drop_index("requests_medication_name_index");
        })
        .await
}
