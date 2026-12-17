use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ListingKind {
    Offer,
    Request,
}

#[model]
pub struct Listing {
    pub id: i64,
    pub message_id: i64,
    pub kind: ListingKind,
    pub medication_name: String,
    pub quantity: Option<String>,
    pub price: Option<Decimal>,
    /// How much of the post the parser understood, 0-100.
    pub confidence: u8,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
