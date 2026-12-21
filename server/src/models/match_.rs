use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MatchStatus {
    Pending,
    Confirmed,
    Rejected,
}

#[model]
pub struct Match {
    pub id: i64,
    pub offer_id: i64,
    pub request_id: i64,
    /// Why the two sides belong together, in one sentence a shop can read.
    pub reason: Option<String>,
    /// What was agreed after contact, entered on the screen. Not read out of a message.
    pub agreed_price: Option<Decimal>,
    #[default]
    pub status: MatchStatus,
    pub reviewed_at: Option<Timestamp>,
    pub notes: Option<String>,
    /// The exact question the model was asked when it proposed this pair.
    pub asked: Option<String>,
    /// The model's reply, verbatim, before it was parsed.
    pub answer: Option<String>,
    /// Which model answered, and which prompt asked.
    pub model: Option<String>,
    pub prompt_version: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
