use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct MedicationAlias {
    pub id: i64,
    pub alias: String,
    pub master_medication_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
