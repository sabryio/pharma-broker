use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RequestStatus {
    Active,
    Matched,
    Fulfilled,
    Withdrawn,
}

#[model]
pub struct Request {
    pub id: i64,
    pub message_id: i64,
    pub medication_name: String,
    /// The strength the post wrote, e.g. "1جم". Part of what the medicine is, kept beside the name
    /// so a strength can be asked for on its own instead of being cut out of the name.
    pub concentration: Option<String>,
    /// What the buyer said they would pay, when they said it.
    #[default]
    pub status: RequestStatus,
    pub reading_id: Option<i64>,
    pub confidence: u8,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
