use laravel::model::create;
use laravel::queue::{Queueable, job};

use crate::actions::parse;
use crate::models::{Listing, Message};

#[derive(Queueable)]
pub struct ParseMessage {
    pub message_id: i64,
}

#[job]
impl ParseMessage {
    async fn handle(self) -> laravel::Result<()> {
        let message = Message::find_or_fail(self.message_id).await?;

        let Some(listing) = parse::parse(&message.content) else {
            return Ok(());
        };

        create!(Listing {
            message_id: message.id,
            kind: listing.kind,
            medication_name: &listing.medication_name,
            quantity: listing.quantity.clone(),
            price: listing.price,
            confidence: listing.confidence,
        })
        .await?;

        Ok(())
    }
}
