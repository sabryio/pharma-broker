use laravel::numeric::Decimal;

use crate::actions::parse;
use crate::config::AiParser;
use crate::models::{ListingKind, ReadingSource};
use crate::services::pharma_parser;

/// One reading of one message, by whichever reader answered.
#[derive(Debug, Clone)]
pub struct Reading {
    pub kind: ListingKind,
    pub medication_name: String,
    pub quantity: Option<String>,
    pub price: Option<Decimal>,
    pub expiry: Option<String>,
    pub confidence: u8,
    pub source: ReadingSource,
    pub model: Option<String>,
    pub prompt_version: String,
    pub raw_output: Option<String>,
    pub error: Option<String>,
}

/// Reads a message with the model when one is configured, and with the deterministic reader
/// otherwise or when the model fails. `None` only when neither found an offer or a request.
pub async fn read(text: &str, config: &AiParser) -> Option<Reading> {
    match pharma_parser::read(text, config).await {
        Ok(reading) => Some(Reading {
            kind: reading.kind,
            medication_name: reading.medication_name,
            quantity: reading.quantity,
            price: reading.price,
            expiry: reading.expiry,
            confidence: reading.confidence,
            source: ReadingSource::Model,
            model: Some(config.model.clone()),
            prompt_version: config.prompt_version.clone(),
            raw_output: Some(reading.raw_output),
            error: None,
        }),
        Err(error) => fallback(text, config, error),
    }
}

fn fallback(text: &str, config: &AiParser, error: String) -> Option<Reading> {
    let parsed = parse::parse(text)?;

    Some(Reading {
        kind: parsed.kind,
        medication_name: parsed.medication_name,
        quantity: parsed.quantity,
        price: parsed.price,
        expiry: None,
        confidence: parsed.confidence,
        source: ReadingSource::Fallback,
        model: None,
        prompt_version: config.prompt_version.clone(),
        raw_output: None,
        error: Some(error),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unconfigured() -> AiParser {
        AiParser {
            base_url: None,
            model: "qwen".to_owned(),
            api_key: None,
            prompt_version: "1".to_owned(),
        }
    }

    #[tokio::test]
    async fn falls_back_to_the_deterministic_reader_and_says_why() {
        let reading = read("متوفر اوجمنتين 20 علبه سعر 95", &unconfigured())
            .await
            .unwrap();

        assert_eq!(reading.source, ReadingSource::Fallback);
        assert_eq!(reading.kind, ListingKind::Offer);
        assert_eq!(reading.quantity.as_deref(), Some("20 علبه"));
        assert_eq!(reading.error.as_deref(), Some("AI_BASE_URL is not set"));
    }

    #[tokio::test]
    async fn returns_nothing_for_a_post_that_is_neither_an_offer_nor_a_request() {
        assert!(read("ازيك يا دكتور", &unconfigured()).await.is_none());
    }
}
