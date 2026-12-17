use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PriorityMedication {
    pub id: i64,
    pub master_medication_id: i64,
    /// When it became a priority. `None` means it always was one, which is a fact the screen shows
    /// as "from the beginning" rather than inventing a date.
    pub active_from: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
