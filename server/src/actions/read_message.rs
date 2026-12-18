use crate::config::AiParser;
use crate::models::ReadingKind;
use crate::services::pharma_parser;

/// One reading of one message, as the model gave it.
#[derive(Debug, Clone)]
pub struct Reading {
    pub kind: ReadingKind,
    pub medication_name: String,
    pub concentration: Option<String>,
    /// The four things a post may state, and the words each was taken from. Optional all the way
    /// through: a post that states no price produces a reading with no price.
    pub quantity: Option<String>,
    pub unit: Option<String>,
    pub price: Option<String>,
    pub expiry: Option<String>,
    pub quantity_text: Option<String>,
    pub unit_text: Option<String>,
    pub price_text: Option<String>,
    pub expiry_text: Option<String>,
    pub confidence: u8,
    pub model: Option<String>,
    pub prompt_version: String,
    pub raw_output: Option<String>,
}

/// Reads a message with the model.
///
/// There is no second reader. The rules that used to pull a name, a strength and a price out of the
/// text are gone, so a message the model cannot read is a failure and is recorded as one - nothing
/// downstream is handed a guess dressed as a reading.
pub async fn read(text: &str, config: &AiParser) -> Result<Reading, pharma_parser::ReadError> {
    let reading = pharma_parser::read(text, config).await?;

    Ok(Reading {
        kind: reading.kind,
        medication_name: reading.medication_name,
        concentration: reading.concentration,
        quantity: reading.quantity,
        unit: reading.unit,
        price: reading.price,
        expiry: reading.expiry,
        quantity_text: reading.quantity_text,
        unit_text: reading.unit_text,
        price_text: reading.price_text,
        expiry_text: reading.expiry_text,
        confidence: reading.confidence,
        model: Some(config.model.clone()),
        prompt_version: config.prompt_version.clone(),
        raw_output: Some(reading.raw_output),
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

    /// Red if a fallback comes back: with no model configured this must be a failure that says why,
    /// not a reading invented from the words.
    #[tokio::test]
    async fn a_message_with_no_reader_is_a_failure_and_not_a_guess() {
        let error = read("متوفر اوجمنتين 20 علبه سعر 95", &unconfigured())
            .await
            .expect_err("no model, no reading");

        assert_eq!(error.message, "AI_BASE_URL is not set");
        assert!(error.raw_output.is_none(), "nothing came back, so nothing is kept");
    }
}
