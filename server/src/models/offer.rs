use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OfferStatus {
    Active,
    Matched,
    Expired,
    Withdrawn,
}

#[model]
pub struct Offer {
    pub id: i64,
    pub message_id: i64,
    pub medication_name: String,
    pub quantity: Option<String>,
    pub price: Option<Decimal>,
    /// The expiry as the post wrote it, e.g. "4/27".
    pub expiry: Option<String>,
    #[default]
    pub status: OfferStatus,
    pub reading_id: Option<i64>,
    pub confidence: u8,
    pub group_jid: String,
    pub sender_phone: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
