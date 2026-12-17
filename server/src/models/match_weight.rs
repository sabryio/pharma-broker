use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct MatchWeight {
    pub id: i64,
    /// The factor the matcher scores. One row per factor, so a weight is never defined twice.
    pub factor: String,
    /// How much the factor can add to a score, 0-100.
    pub weight: i64,
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
