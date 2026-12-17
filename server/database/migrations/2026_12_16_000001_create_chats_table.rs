use laravel::db::Transaction;

/// One conversation: a number for a direct chat, a `<id>@g.us` JID for a group. `name` is what
/// whatsclaw's cache knew when the message arrived, so a group renamed later keeps its old name on
/// old messages rather than rewriting history.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chats", |table| {
            table.id();
            table.string("jid").unique();
            table.string("kind");
            table.string("name").nullable();
            table.timestamps();
        })
        .await
}
