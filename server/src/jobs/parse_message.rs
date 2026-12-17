use laravel::config::Section;
use laravel::model::create;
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
