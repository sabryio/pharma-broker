use laravel::http::client;
use laravel::numeric::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::AiParser;
use crate::models::ListingKind;

/// What the model said, before anything else touched it.
#[derive(Debug)]
pub struct ModelReading {
    pub kind: ListingKind,
    pub medication_name: String,
    pub quantity: Option<String>,
    pub price: Option<Decimal>,
    pub expiry: Option<String>,
    pub confidence: u8,
    pub raw_output: String,
}

#[derive(Debug, Deserialize)]
struct Reply {
    kind: Option<String>,
    medication_name: Option<String>,
    quantity: Option<String>,
    price: Option<String>,
    expiry: Option<String>,
    confidence: Option<u8>,
}

const PROMPT: &str = "You read Egyptian-Arabic posts from pharmacy WhatsApp groups. Reply with one JSON object and nothing else, with these keys: kind (\"offer\" when the post says the medicine is available, \"request\" when the post is asking for it), medication_name, quantity (as written), price (a number only, or null), expiry (as written, or null), confidence (0-100, how sure you are). Never invent a field you cannot read; use null.";

/// Asks the configured model to read one message. Any failure is returned, never swallowed, so the
/// caller can fall back and record why.
pub async fn read(text: &str, config: &AiParser) -> Result<ModelReading, String> {
    let Some(base_url) = config.base_url.as_deref() else {
        return Err("AI_BASE_URL is not set".to_owned());
    };

    let mut request = client::post(format!(
        "{}/chat/completions",
        base_url.trim_end_matches('/')
    ))
    .accept_json();

    if let Some(key) = config.api_key.as_deref() {
        request = request.token(key);
    }

    let response = request
        .json(json!({
            "model": config.model,
            "temperature": 0,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": PROMPT },
                { "role": "user", "content": text }
            ]
        }))
        .await
        .map_err(|error| error.to_string())?;

    if !response.successful() {
        return Err(format!("the model answered {}", response.status()));
    }

    let payload: Value = response
        .json()
        .map_err(|error| format!("the model's reply was not JSON: {error}"))?;

    let raw_output = payload["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| "the model's reply carried no content".to_owned())?
        .to_owned();

    let reply: Reply = serde_json::from_str(&raw_output).map_err(|error| {
        format!("the model's content was not the JSON object we asked for: {error}")
    })?;

    validate(reply, raw_output)
}

fn validate(reply: Reply, raw_output: String) -> Result<ModelReading, String> {
    let kind = match reply.kind.as_deref() {
        Some("offer") => ListingKind::Offer,
        Some("request") => ListingKind::Request,
        other => {
            return Err(format!(
                "the model said kind {other:?}, which is neither offer nor request"
            ));
        }
    };

    let medication_name = reply
        .medication_name
        .filter(|name| !name.trim().is_empty())
        .ok_or_else(|| "the model returned no medication name".to_owned())?;

    let price = match reply.price.as_deref().map(str::trim) {
        None | Some("") | Some("null") => None,
        Some(price) => {
            if price.starts_with('-') {
                return Err(format!("the model returned a negative price: {price}"));
            }

            match price.parse::<Decimal>() {
                Ok(price) => Some(price),
                Err(_) => {
                    return Err(format!(
                        "the model returned a price that is not a number: {price}"
                    ));
                }
            }
        }
    };

    Ok(ModelReading {
        kind,
        medication_name: medication_name.trim().to_owned(),
        quantity: reply.quantity.filter(|value| !value.trim().is_empty()),
        price,
        expiry: reply.expiry.filter(|value| !value.trim().is_empty()),
        confidence: reply.confidence.unwrap_or(0).min(100),
        raw_output,
    })
}
