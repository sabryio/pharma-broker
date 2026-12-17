use laravel::model::model;
use laravel::numeric::Decimal;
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
    pub quantity: Option<String>,
    /// What the buyer said they would pay, when they said it.
    pub target_price: Option<Decimal>,
    #[default]
    pub status: RequestStatus,
    pub reading_id: Option<i64>,
    pub confidence: u8,
    pub group_jid: String,
    pub sender_phone: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
