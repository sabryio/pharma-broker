use laravel::config::Section;
use laravel::model::create;
use laravel::queue::{Queueable, job};

use crate::actions::read_message;
use crate::config::AiParser;
use crate::models::{Listing, ListingKind, Message, MessageReading, Offer, Request};

#[derive(Queueable)]
pub struct ParseMessage {
    pub message_id: i64,
}

#[job]
impl ParseMessage {
    async fn handle(self, parser: Section<AiParser>) -> laravel::Result<()> {
        let message = Message::find_or_fail(self.message_id).await?;

        let Some(reading) = read_message::read(&message.content, &parser).await else {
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

        create!(Listing {
            message_id: message.id,
            kind: reading.kind,
            medication_name: &reading.medication_name,
            quantity: reading.quantity.clone(),
            price: reading.price.clone(),
            confidence: reading.confidence,
        })
        .await?;

        match reading.kind {
            ListingKind::Offer => {
                create!(Offer {
                    message_id: message.id,
                    reading_id: Some(stored.id),
                    medication_name: &reading.medication_name,
                    quantity: reading.quantity.clone(),
                    price: reading.price.clone(),
                    expiry: reading.expiry.clone(),
                    confidence: reading.confidence,
                    group_jid: &message.group_jid,
                    sender_phone: message.sender_phone.clone(),
                })
                .await?;
            }
            ListingKind::Request => {
                create!(Request {
                    message_id: message.id,
                    reading_id: Some(stored.id),
                    medication_name: &reading.medication_name,
                    quantity: reading.quantity.clone(),
                    target_price: reading.price.clone(),
                    confidence: reading.confidence,
                    group_jid: &message.group_jid,
                    sender_phone: message.sender_phone.clone(),
                })
                .await?;
            }
        }

        Ok(())
    }
}
