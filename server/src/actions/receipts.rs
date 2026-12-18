//! Where an outbound message stands, as the gateway reports it.
//!
//! whatsclaw sends `message.status` with `data.message` carrying the message's own provider id and
//! its new `state` (consumer contract §5, §5.1). Until this module existed the receiver answered
//! those deliveries `2xx` and dropped them, so `messages.state` was a column with no writer: a send
//! said `sent` because the send wrote it, and nothing ever said `delivered` or `read`.
//!
//! Receipt streams arrive out of order, twice, and with states this build has never heard of. So the
//! decision - apply or ignore - is a pure function, tested on its own, and the database write is the
//! only thing the caller has to get right.

use laravel::db::AssertSqlSafe;

use crate::models::Message;

/// What to do with a receipt that just arrived.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Receipt {
    /// Ahead of what the row says: write it.
    Apply,
    /// At or behind what the row already says: writing it would move the state backwards.
    NotAhead,
    /// A state this build does not know. Ignored, not an error: the gateway may learn one first.
    Unknown,
    /// No message with that provider id on this server.
    NoSuchMessage,
}

/// Where a state sits on the ladder. `None` is "this build does not know it".
///
/// `failed` shares the first rung with `sent` rather than sitting above `read`: a failure followed by
/// a successful retry is normal and must be able to move forward, while a failure arriving after a
/// `read` must not overwrite it. Comparing strings would put `delivered` before `read` and `failed`
/// after both, which is wrong in exactly the cases that matter.
fn rank(state: &str) -> Option<u8> {
    match state {
        "sent" | "failed" => Some(1),
        "delivered" => Some(2),
        "read" => Some(3),
        _ => None,
    }
}

/// Apply the receipt only when it is ahead of what the row already says.
pub fn decide(current: Option<&str>, incoming: &str) -> Receipt {
    let Some(next) = rank(incoming) else {
        return Receipt::Unknown;
    };

    match current.and_then(rank) {
        Some(now) if now >= next => Receipt::NotAhead,
        _ => Receipt::Apply,
    }
}

/// Store one receipt, keyed by WhatsApp's message id - the id receipts refer to (contract §6).
pub async fn record(provider_message_id: &str, state: &str) -> laravel::Result<Receipt> {
    // An unknown state is refused before the lookup: it is not this server's business whether the
    // message exists when the state could never be written to it.
    if rank(state).is_none() {
        return Ok(Receipt::Unknown);
    }

    let Some(message) = Message::query()
        .filter(Message::provider_message_id.eq(provider_message_id))
        .first()
        .await?
    else {
        return Ok(Receipt::NoSuchMessage);
    };

    let decision = decide(message.state.as_deref(), state);

    if decision == Receipt::Apply {
        laravel::db::transaction(async |tx| {
            tx.query(AssertSqlSafe(
                "update messages set state = ?, updated_at = ? where id = ?".to_owned(),
            ))
            .bind(state.to_owned())
            .bind(laravel::now().timestamp())
            .bind(message.id)
            .statement()
            .await?;

            Ok(())
        })
        .await?;
    }

    Ok(decision)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receipt_ahead_of_the_row_is_written() {
        assert_eq!(decide(Some("sent"), "delivered"), Receipt::Apply);
        assert_eq!(decide(Some("delivered"), "read"), Receipt::Apply);
        assert_eq!(decide(Some("sent"), "read"), Receipt::Apply);
        assert_eq!(decide(None, "delivered"), Receipt::Apply);
    }

    /// The case a naive writer passes and a real stream breaks: `read` first, then a late
    /// `delivered` (a retry, a replay, or two endpoints). The row must still say `read`.
    #[test]
    fn a_late_delivered_after_a_read_does_not_move_the_state_backwards() {
        assert_eq!(decide(Some("read"), "delivered"), Receipt::NotAhead);
        assert_eq!(decide(Some("read"), "sent"), Receipt::NotAhead);
        assert_eq!(decide(Some("delivered"), "delivered"), Receipt::NotAhead);
    }

    /// A failed send that later succeeds must be able to move forward, and a failure that arrives
    /// after the message was read must not undo it.
    #[test]
    fn failed_is_the_first_rung_not_the_last() {
        assert_eq!(decide(Some("failed"), "delivered"), Receipt::Apply);
        assert_eq!(decide(Some("read"), "failed"), Receipt::NotAhead);
        assert_eq!(decide(Some("sent"), "failed"), Receipt::NotAhead);
    }

    #[test]
    fn a_state_this_build_does_not_know_is_ignored() {
        assert_eq!(decide(Some("sent"), "played"), Receipt::Unknown);
        assert_eq!(decide(None, "played"), Receipt::Unknown);
    }

    /// The row is the thing that must not regress, so the test drives the real writer: delivered,
    /// then read, then a late delivered again, and the row ends on read.
    #[tokio::test]
    async fn the_out_of_order_pair_leaves_the_row_on_read() {
        let app = crate::testing::create();

        app.scope(async || {
            laravel::db::transaction(async |tx| {
                tx.query(AssertSqlSafe(
                    "insert into messages (external_id, provider_message_id, direction, peer, chat, \
                     kind, state, created_at, updated_at) values ('wa-1', 'wamid-1', 'outbound', \
                     '201000000000', 'direct', 'text', 'sent', 1, 1)"
                        .to_owned(),
                ))
                .statement()
                .await?;

                Ok(())
            })
            .await
            .unwrap();

            assert_eq!(record("wamid-1", "delivered").await.unwrap(), Receipt::Apply);
            assert_eq!(record("wamid-1", "read").await.unwrap(), Receipt::Apply);
            assert_eq!(
                record("wamid-1", "delivered").await.unwrap(),
                Receipt::NotAhead,
                "a late delivered must not overwrite read"
            );

            let row = Message::query()
                .filter(Message::provider_message_id.eq("wamid-1"))
                .first()
                .await
                .unwrap()
                .unwrap();

            assert_eq!(row.state.as_deref(), Some("read"));
        })
        .await;
    }

    #[tokio::test]
    async fn a_receipt_for_a_message_we_never_sent_is_reported_not_written() {
        let app = crate::testing::create();

        app.scope(async || {
            assert_eq!(
                record("wamid-unknown", "delivered").await.unwrap(),
                Receipt::NoSuchMessage
            );
        })
        .await;
    }
}
