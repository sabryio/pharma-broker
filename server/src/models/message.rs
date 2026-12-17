use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Message {
    pub id: i64,
    /// The gateway's own message id. Unique, because webhook deliveries retry.
    pub external_id: String,
    /// Which linked WhatsApp session delivered it.
    pub session_key: String,
    pub group_jid: String,
    pub group_name: Option<String>,
    pub sender_jid: Option<String>,
    pub sender_phone: Option<String>,
    pub sender_name: Option<String>,
    pub content: String,
    #[column("sent_at")]
    pub sent_unix: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
