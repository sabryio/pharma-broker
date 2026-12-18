use laravel::config::Section;
use laravel::model::create;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::actions::read_message;
use crate::config::AiParser;
use crate::models::{Message, MessageReading, Offer, ReadingKind, Request};

#[derive(Queueable)]
pub struct ParseMessage {
    pub message_id: i64,
}

#[job]
impl ParseMessage {
    async fn handle(self, parser: Section<AiParser>) -> laravel::Result<()> {
        let message = Message::find_or_fail(self.message_id).await?;

        // A post is read once. Running the reader again for the same message - a reparse, a retried
        // delivery, a sweep picking up a row whose first attempt died half way - must not write a
        // second reading or a second offer: one post is one offer, and a duplicate is a real row in
        // the shop's data that somebody then has to explain.
        // A reading that failed is not a reading: it is an attempt, and the message is still unread.
        // Only a reading that actually read something stops the reader from trying again, which is
        // what makes "reparse the failed ones" mean something.
        let read_already = MessageReading::query()
            .filter(MessageReading::message_id.eq(message.id))
            .get()
            .await?
            .iter()
            .any(|reading| reading.error.is_none());

        if read_already {
            return Ok(());
        }

        // A copy of a post that another message already owns is not read at all: the post is one
        // post, and its owner's reading is what every sighting points at. Red if this goes - a
        // reparse of a copy, or a sweep that re-dispatches one, would buy a second model call and
        // write a second offer for one thing the shop said once.
        if message.reading_message_id.is_some() {
            return Ok(());
        }

        // The same question asked again here, and this is the copy that matters: two deliveries that
        // land at the same instant can both find no earlier message, because on a database whose ids
        // come from a sequence the earlier row is not visible until it commits. By the time this
        // reader runs, both rows are committed, so the later one sees its sibling and steps aside -
        // which is what stops the race costing a second model call and a second offer.
        if let Some(owner) = earlier_sibling(&message).await? {
            link_to_owner(message.id, owner).await?;

            return Ok(());
        }

        let reading = match read_message::read(message.body.as_deref().unwrap_or_default(), &parser).await {
            Ok(reading) => reading,
            Err(error) => {
                // The model did not answer. The attempt is recorded so the failed list and the
                // AI-health screen can say what went wrong, and no offer or request is written -
                // there is no second reader to fill the gap with a guess.
                create!(MessageReading {
                    message_id: message.id,
                    source: crate::models::ReadingSource::Model,
                    model: Some(parser.model.clone()),
                    prompt_version: &parser.prompt_version,
                    // The model's own words, kept even though the reading failed: with no rules left
                    // in Rust, this string is the only evidence of what it actually answered.
                    raw_output: error.raw_output.clone(),
                    kind: None,
                    medication_name: None,
                    concentration: None,
                    quantity: None,
                    unit: None,
                    price: None,
                    expiry: None,
                    quantity_text: None,
                    unit_text: None,
                    price_text: None,
                    expiry_text: None,
                    confidence: None,
                    error: Some(error.message),
                })
                .await?;

                return Ok(());
            }
        };

        // The guard above is a read, and a read cannot stop a second worker that read before the
        // first one committed. The unique index on message_id can, and losing that race is not an
        // error to report: the post has been read, by somebody, and this worker has nothing to add.
        let stored = match create_reading(&message, &reading).await {
            Ok(stored) => stored,
            Err(error) => {
                if MessageReading::query()
                    .filter(MessageReading::message_id.eq(message.id))
                    .exists()
                    .await?
                {
                    return Ok(());
                }

                return Err(error);
            }
        };

        // The listing is written on the side the model chose, and a second worker that lost the
        // reading race above can still arrive here: the unique index on message_id is what stops the
        // shop seeing one post twice, and the loser leaves quietly.
        let listed = match reading.kind {
            ReadingKind::Offer => create!(Offer {
                message_id: message.id,
                reading_id: Some(stored.id),
                medication_name: &reading.medication_name,
                concentration: reading.concentration.clone(),
                confidence: reading.confidence,
            })
            .await
            .map(|_| ()),
            ReadingKind::Request => create!(Request {
                message_id: message.id,
                reading_id: Some(stored.id),
                medication_name: &reading.medication_name,
                concentration: reading.concentration.clone(),
                confidence: reading.confidence,
            })
            .await
            .map(|_| ()),
        };

        if let Err(error) = listed {
            let already = match reading.kind {
                ReadingKind::Offer => Offer::query().filter(Offer::message_id.eq(message.id)).exists().await?,
                ReadingKind::Request => {
                    Request::query()
                        .filter(Request::message_id.eq(message.id))
                        .exists()
                        .await?
                }
            };

            if already {
                return Ok(());
            }

            return Err(error);
        }

        Ok(())
    }
}

/// The reading row for one message, as the model gave it.
async fn create_reading(
    message: &Message,
    reading: &crate::actions::read_message::Reading,
) -> laravel::Result<MessageReading> {
    create!(MessageReading {
        message_id: message.id,
        source: crate::models::ReadingSource::Model,
        model: reading.model.clone(),
        prompt_version: &reading.prompt_version,
        raw_output: reading.raw_output.clone(),
        kind: Some(reading.kind),
        medication_name: Some(reading.medication_name.clone()),
        concentration: reading.concentration.clone(),
        quantity: reading.quantity.clone(),
        unit: reading.unit.clone(),
        price: reading.price.clone(),
        expiry: reading.expiry.clone(),
        quantity_text: reading.quantity_text.clone(),
        unit_text: reading.unit_text.clone(),
        price_text: reading.price_text.clone(),
        expiry_text: reading.expiry_text.clone(),
        confidence: Some(reading.confidence),
        error: None,
    })
    .await
}

/// How long a copy may still join an earlier post. The same twelve hours the ingest uses: the window
/// decides what counts as the same post, and both places have to agree on it.
const REUSE_WINDOW_HOURS: i64 = 12;

/// The earlier message carrying this fingerprint, if there is one inside the window.
async fn earlier_sibling(message: &Message) -> laravel::Result<Option<i64>> {
    let Some(fingerprint) = message.fingerprint.as_deref() else {
        return Ok(None);
    };

    let cutoff = laravel::now().minus(REUSE_WINDOW_HOURS.hours());

    let earlier = Message::query()
        .filter(Message::fingerprint.eq(fingerprint))
        .filter(Message::id.lt(message.id))
        .filter(Message::created_at.ge(cutoff))
        .order_by(Message::id.asc())
        .first()
        .await?;

    Ok(earlier.map(|row| row.id))
}

/// Point this message at the post that owns it, so the copy says what it is.
async fn link_to_owner(message_id: i64, owner_id: i64) -> laravel::Result<()> {
    laravel::db::transaction(async |tx| {
        tx.query(laravel::db::AssertSqlSafe(
            "update messages set reading_message_id = ? where id = ?".to_owned(),
        ))
        .bind(owner_id)
        .bind(message_id)
        .statement()
        .await?;

        Ok(())
    })
    .await
}
