use laravel::model::model;
use laravel::time::Timestamp;

/// What the gateway last said about one session, and why.
#[model]
pub struct SessionState {
    pub id: i64,
    pub session_id: String,
    pub status: String,
    pub reason: Option<String>,
    pub source: String,
    pub recorded_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
