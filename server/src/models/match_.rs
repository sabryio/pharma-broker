use laravel::model::model;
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
    /// 0-100, from the matching engine.
    pub score: u8,
    #[default]
    pub status: MatchStatus,
    pub reviewed_at: Option<Timestamp>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
