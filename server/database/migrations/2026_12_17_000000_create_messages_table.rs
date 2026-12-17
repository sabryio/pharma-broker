use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("messages", |table| {
            table.id();
            table.string("external_id").unique();
            table.string("provider_message_id").nullable();
            table.string("group_jid");
            table.string("group_name").nullable();
            table.string("sender_jid").nullable();
            table.string("sender_phone").nullable();
            table.string("sender_name").nullable();
            table.text("content");
            table.string("media").nullable();
            table.string("media_refused").nullable();
            table.string("sent_at").nullable();
            table.timestamps();

            table.index(["group_jid", "created_at"]);
        })
        .await
}
