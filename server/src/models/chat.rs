use laravel::model::model;
use laravel::time::Timestamp;

/// One conversation: `direct` or `group`, keyed on the JID.
#[model]
pub struct Chat {
    pub id: i64,
    pub jid: String,
    pub kind: String,
    pub name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
