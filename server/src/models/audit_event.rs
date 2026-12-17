use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct AuditEvent {
    pub id: i64,
    /// Who did it. `None` means the system did, which is a fact and not a missing field.
    pub actor_id: Option<i64>,
    /// What they did, as a code the screen names: `match.confirmed`, `medication.renamed`.
    pub action: String,
    /// What they did it to: `match`, `medication`, `priority_medication`.
    pub subject_type: String,
    pub subject_id: i64,
    /// What they wrote, when the action carries words - a review note, a corrected name.
    pub detail: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
