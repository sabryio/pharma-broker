use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReadingKind {
    Offer,
    Request,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReadingSource {
    Model,
    Fallback,
}

/// One attempt at reading a message, kept so a reviewer can see what produced a row and why.
#[model]
pub struct MessageReading {
    pub id: i64,
    pub message_id: i64,
    pub source: ReadingSource,
    pub model: Option<String>,
    pub prompt_version: String,
    /// The model's exact reply, before validation. Null when the fallback read the message.
    pub raw_output: Option<String>,
    pub kind: Option<ReadingKind>,
    pub medication_name: Option<String>,
    pub concentration: Option<String>,
    /// What the post stated: how many, in what, at what price, expiring when. Each absent when the
    /// post did not state it - never a zero and never an empty string.
    pub quantity: Option<String>,
    pub unit: Option<String>,
    pub price: Option<String>,
    pub expiry: Option<String>,
    /// The words in the post each value was taken from, so a wrong value can be traced to the
    /// sentence it came from rather than argued about.
    pub quantity_text: Option<String>,
    pub unit_text: Option<String>,
    pub price_text: Option<String>,
    pub expiry_text: Option<String>,
    pub confidence: Option<u8>,
    /// Why the model did not answer, when it did not.
    pub error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
