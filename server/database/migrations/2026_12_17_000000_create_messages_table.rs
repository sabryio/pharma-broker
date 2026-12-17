use laravel::db::Transaction;

/// The message as whatsclaw stores it (`apps/backend/docs/consumer-contract.md` §5.1, serialised
/// from `message_log.rs:447-497`): `peer` is the chat, `sender` is the writer, and the two are kept
/// apart so a group post is never attributed to the group.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("messages", |table| {
            table.id();
            // whatsclaw's id, null until the gateway answers: a send that fails still has a row.
            table.string("external_id").nullable().unique();
            // WhatsApp's id, which receipts refer to: null when a send never went out.
            table.string("provider_message_id").nullable();
            table.string("direction");
            table.string("peer");
            table.string("chat");
            table.string("sender").nullable();
            table.string("sender_number").nullable();
            table.string("sender_jid").nullable();
            table.string("group_name").nullable();
            // The writer and the conversation as rows, so a page can name them once instead of
            // parsing the wire strings. The strings above stay as received: they are the payload
            // whatsclaw sent, and the pair is the audit record of what it said.
            table.foreign_id("participant_id").nullable().references("participants").null_on_delete();
            table.foreign_id("chat_id").nullable().references("chats").null_on_delete();
            table.string("kind");
            table.text("body").nullable();
            // What makes two posts the same post: the sender and the content with its figures, and
            // nothing the model produced. Indexed because every delivery looks it up before the
            // reader is allowed to spend a model call.
            table.string("fingerprint").nullable().index();
            // Set when this post was a copy of an earlier one: the message whose reading it reused.
            // The row stays - it really was posted in that group - and the offer stays one.
            table.foreign_id("reading_message_id").nullable().references("messages").null_on_delete();
            table.string("state").nullable();
            table.string("media_mime").nullable();
            table.big_integer("media_size_bytes").nullable();
            table.string("media_file_name").nullable();
            table.string("media_refused").nullable();
            table.string("media_path").nullable();
            table.big_integer("media_bytes").nullable();
            table.string("media_error").nullable();
            // Why a send failed, in the words the screen shows: unauthorized, session_gone,
            // bad_request, rate_limited, unavailable or failed.
            table.string("send_error").nullable();
            table.string("sent_at").nullable();
            table.timestamps();

            table.index(["peer", "created_at"]);
        })
        .await
}
