use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Message {
    pub id: i64,
    /// whatsclaw's own id for the stored message. Unique, and the ingest key.
    pub external_id: String,
    /// WhatsApp's id, which receipts refer to.
    pub provider_message_id: Option<String>,
    pub group_jid: String,
    pub group_name: Option<String>,
    pub sender_jid: Option<String>,
    pub sender_phone: Option<String>,
    pub sender_name: Option<String>,
    pub content: String,
    /// What the message says it carries; the bytes come from GET /api/messages/{id}/media.
    pub media: Option<String>,
    pub media_refused: Option<String>,
    /// The message's own time, as the ISO string the delivery carries.
    #[column("sent_at")]
    pub sent_iso: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
