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
        if MessageReading::query()
            .filter(MessageReading::message_id.eq(message.id))
            .exists()
            .await?
        {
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

        let Some(reading) = read_message::read(message.body.as_deref().unwrap_or_default(), &parser).await else {
            return Ok(());
        };

        let stored = create!(MessageReading {
            message_id: message.id,
            source: reading.source,
            model: reading.model.clone(),
            prompt_version: &reading.prompt_version,
            raw_output: reading.raw_output.clone(),
            kind: Some(reading.kind),
            medication_name: Some(reading.medication_name.clone()),
            quantity: reading.quantity.clone(),
            price: reading.price.clone(),
            expiry: reading.expiry.clone(),
            confidence: Some(reading.confidence),
            error: reading.error.clone(),
        })
        .await?;

        match reading.kind {
            ReadingKind::Offer => {
                create!(Offer {
                    message_id: message.id,
                    reading_id: Some(stored.id),
                    medication_name: &reading.medication_name,
                    quantity: reading.quantity.clone(),
                    price: reading.price.clone(),
                    expiry: reading.expiry.clone(),
                    confidence: reading.confidence,
                })
                .await?;
            }
            ReadingKind::Request => {
                create!(Request {
                    message_id: message.id,
                    reading_id: Some(stored.id),
                    medication_name: &reading.medication_name,
                    quantity: reading.quantity.clone(),
                    target_price: reading.price.clone(),
                    confidence: reading.confidence,
                })
                .await?;
            }
        }

        Ok(())
    }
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
