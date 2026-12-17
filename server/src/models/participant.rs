use laravel::model::model;
use laravel::time::Timestamp;

/// One person on WhatsApp, keyed on the JID whatsclaw sends.
#[model]
pub struct Participant {
    pub id: i64,
    pub jid: String,
    pub number: Option<String>,
    pub name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
