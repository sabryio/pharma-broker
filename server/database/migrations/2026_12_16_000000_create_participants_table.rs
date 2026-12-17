use laravel::db::Transaction;

/// One person on WhatsApp: the writer of a message. Keyed on the JID, which is whatsclaw's stable
/// identity for a number; the number and the name are what we know about them, and either can be
/// missing (a group member named only by a LID has no number we can trust).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("participants", |table| {
            table.id();
            table.string("jid").unique();
            table.string("number").nullable();
            table.string("name").nullable();
            table.timestamps();
        })
        .await
}
