use laravel::model::model;
use laravel::time::Timestamp;

/// One message whatsclaw stored, keyed on its own id.
#[model]
pub struct Message {
    pub id: i64,
    /// whatsclaw's id: the ingest key, stable across reconnects and re-pairs. Null while a send
    /// has no answer yet, and for a send that failed.
    pub external_id: Option<String>,
    /// WhatsApp's id, which receipts refer to. Null when a send never went out.
    pub provider_message_id: Option<String>,
    pub direction: String,
    /// The chat: a number for a 1:1, `<id>@g.us` for a group. Never the sender.
    pub peer: String,
    pub chat: String,
    /// The writer, as a JID. Null for outbound.
    pub sender: Option<String>,
    /// The writer's number: null for outbound, and null in a group named only by a LID.
    pub sender_number: Option<String>,
    /// Omitted by whatsclaw when unknown.
    pub sender_jid: Option<String>,
    /// Omitted by whatsclaw when its cache had no entry.
    pub group_name: Option<String>,
    /// The writer and the conversation as rows; null when the wire carried no JID to key on.
    pub participant_id: Option<i64>,
    pub chat_id: Option<i64>,
    pub kind: String,
    /// The text, or a media caption. Null when the message has no text.
    pub body: Option<String>,
    /// The sender and the content with its figures, hashed. Two posts with the same fingerprint are
    /// the same post seen in another group.
    pub fingerprint: Option<String>,
    /// The message whose reading this one reused, when it was a copy. `None` means this post paid for
    /// its own reading.
    pub reading_message_id: Option<i64>,
    pub state: Option<String>,
    pub media_mime: Option<String>,
    pub media_size_bytes: Option<i64>,
    pub media_file_name: Option<String>,
    /// Why media is missing, when it is: too_large, timed_out, unsupported_kind, too_long,
    /// unavailable or failed.
    pub media_refused: Option<String>,
    /// Where the fetched bytes were written, once they arrived.
    pub media_path: Option<String>,
    pub media_bytes: Option<i64>,
    /// Why they did not arrive, when they did not.
    pub media_error: Option<String>,
    /// Why a send failed, as the contract names it: unauthorized, session_gone, bad_request,
    /// rate_limited, unavailable or failed. Null when the send went out.
    pub send_error: Option<String>,
    /// When the message happened, per the provider.
    #[column("sent_at")]
    pub sent_iso: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
