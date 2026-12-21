use laravel::http::client;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::AiParser;

/// Which prompt this build asks. Stored beside every pairing, so a decision made by an older prompt
/// is still readable as one: the words below can change, and a pairing that cannot say which words
/// produced it is a decision nobody can reproduce.
pub const MATCH_PROMPT_VERSION: &str = "match-v1";

/// What the model is asked for: which of these open posts this one belongs with, and why.
pub const MATCH_PROMPT: &str = "You are given one post and a list of open posts from other pharmacy groups. Decide which of them this post should be matched with. Reply with one JSON array and nothing else, each item with these keys: post_id, reason. Reply with [] if none of them is a match.";

/// One pairing the model chose: which post, and why in its own words.
#[derive(Debug, Deserialize)]
pub struct Suggestion {
    pub post_id: i64,
    pub reason: String,
}

/// What the model was shown and what it answered, kept beside the pairing.
///
/// This is where a decision becomes reproducible, and it is not the same thing as a score. A score
/// made the same two posts produce the same number; this makes a reviewer able to read the question
/// and the answer and see why the pair was made - which is what a shop needs when it asks why these
/// two posts are together. It is also the only record of what was read at the time: a reparse changes
/// the reading, and without this the basis of an old pairing would move under it.
#[derive(Debug)]
pub struct Answer {
    /// The pairings the model named, filtered to the candidates it was actually offered.
    pub suggestions: Vec<Suggestion>,
    /// The exact user message sent, verbatim.
    pub asked: String,
    /// The model's reply, verbatim, before it was parsed.
    pub answer: String,
    /// The model the configuration named.
    pub model: String,
    /// The prompt version, so an older decision can be read as one.
    pub prompt_version: &'static str,
}

/// One open post, as the model sees it.
pub struct Candidate {
    pub post_id: i64,
    pub medication_name: String,
    pub concentration: Option<String>,
    pub text: String,
}

/// Ask the model which of these candidates the post belongs with.
///
/// Rust fetches the candidates and stores the answer; it does not decide. Nothing is filtered by name
/// first: two people spelling one drug differently is exactly the pair that must not be lost - and the
/// name each side is described by is the curated one when a shop has curated that spelling, so the
/// comparison is between medications rather than between the words two people typed.
pub async fn choose(
    post: &str,
    post_medication_name: &str,
    candidates: &[Candidate],
    config: &AiParser,
) -> Result<Answer, String> {
    let Some(base_url) = config.base_url.as_deref() else {
        return Err("AI_BASE_URL is not set".to_owned());
    };

    let listing: Vec<Value> = candidates
        .iter()
        .map(|candidate| {
            json!({
                "post_id": candidate.post_id,
                "medication_name": candidate.medication_name,
                "concentration": candidate.concentration,
                "text": candidate.text,
            })
        })
        .collect();

    // Built once and kept: this exact string is what the model was shown, and it is stored with the
    // pairing rather than rebuilt later from a table that may have changed since.
    let asked = json!({ "post": post, "medication_name": post_medication_name, "open_posts": listing }).to_string();

    let mut request = client::post(format!("{}/chat/completions", base_url.trim_end_matches('/'))).accept_json();

    if let Some(key) = config.api_key.as_deref() {
        request = request.token(key);
    }

    let response = request
        .json(json!({
            "model": config.model,
            "temperature": 0,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": MATCH_PROMPT },
                { "role": "user", "content": asked }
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
    let raw = payload["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| "the model's reply carried no content".to_owned())?;

    let suggestions: Vec<Suggestion> = serde_json::from_str(raw)
        .map_err(|error| format!("the model's content was not the array we asked for: {error}"))?;

    // Only candidates that were actually offered can be chosen: an id the model invented is not a
    // pairing, and pairing a post with itself would be worse than no pairing at all. The raw answer is
    // kept as it came back, so the filtered list and the unfiltered one can both be seen later.
    let suggestions = suggestions
        .into_iter()
        .filter(|suggestion| {
            candidates
                .iter()
                .any(|candidate| candidate.post_id == suggestion.post_id)
        })
        .collect();

    Ok(Answer {
        suggestions,
        asked,
        answer: raw.to_owned(),
        model: config.model.clone(),
        prompt_version: MATCH_PROMPT_VERSION,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_asks_for_ids_and_reasons_and_carries_no_rule() {
        assert!(MATCH_PROMPT.contains("with these keys: post_id, reason"));
        assert!(MATCH_PROMPT.contains("Reply with [] if none of them is a match."));
        assert_eq!(
            MATCH_PROMPT.matches(". ").count() + 1,
            4,
            "four sentences: {MATCH_PROMPT}"
        );
    }
}
