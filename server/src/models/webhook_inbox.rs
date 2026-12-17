use laravel::model::model;
// The table is `webhook_inbox`, singular, because one row is one delivery rather than a plural pile:
// named explicitly so the pluraliser does not invent `webhook_inboxes`.
#[model(table = "webhook_inbox")]
pub struct WebhookInbox {
    pub id: i64,
    /// whatsclaw's delivery id. Unique: a retry is the same row, not a second parse of one post.
    pub delivery_id: String,
    pub event: String,
    /// The body exactly as it arrived, so the work can be redone from the row rather than from memory.
    pub body: String,
    /// `stored`, `processing`, `done` or `failed`.
    pub state: String,
    pub attempts: i64,
    /// Who took it and when. A claim that is older than the timeout is given back by the sweep.
    /// Epoch seconds: compared against a cut-off, never displayed.
    pub claimed_at: Option<i64>,
    pub claimed_by: Option<String>,
    pub finished_at: Option<i64>,
    /// Why the last attempt failed, in the words of whoever failed, for the person who has to look.
    pub error: Option<String>,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,
}
