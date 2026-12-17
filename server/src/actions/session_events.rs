/// What a disconnect means for whoever is watching the session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisconnectAction {
    /// The transport dropped; nothing is wrong with the account, so reconnect and carry on.
    Retryable,
    /// Someone has to act: a person or a credential, not a retry.
    NeedsHuman,
    /// The operator asked for it; neither a retry nor an alarm.
    Requested,
}

/// whatsclaw's closed set of reasons (`crates/domain/src/models.rs:19-46`, carried on
/// `session.disconnected` since main `4bf2bc3`).
pub fn classify_disconnect(reason: Option<&str>) -> DisconnectAction {
    match reason {
        Some("connection_lost" | "connect_failed") => DisconnectAction::Retryable,
        Some("logged_out" | "account_locked" | "temp_banned" | "credentials_expired" | "client_outdated") => {
            DisconnectAction::NeedsHuman
        }
        Some("requested") => DisconnectAction::Requested,
        // `null` means the transport did not say why: treat it as a drop, not as an account problem.
        _ => DisconnectAction::Retryable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_eight_reasons() {
        assert_eq!(
            classify_disconnect(Some("connection_lost")),
            DisconnectAction::Retryable
        );
        assert_eq!(classify_disconnect(Some("connect_failed")), DisconnectAction::Retryable);
        assert_eq!(classify_disconnect(Some("logged_out")), DisconnectAction::NeedsHuman);
        assert_eq!(
            classify_disconnect(Some("account_locked")),
            DisconnectAction::NeedsHuman
        );
        assert_eq!(classify_disconnect(Some("temp_banned")), DisconnectAction::NeedsHuman);
        assert_eq!(
            classify_disconnect(Some("credentials_expired")),
            DisconnectAction::NeedsHuman
        );
        assert_eq!(
            classify_disconnect(Some("client_outdated")),
            DisconnectAction::NeedsHuman
        );
        assert_eq!(classify_disconnect(Some("requested")), DisconnectAction::Requested);
    }

    #[test]
    fn a_missing_reason_is_a_drop_not_an_account_problem() {
        assert_eq!(classify_disconnect(None), DisconnectAction::Retryable);
    }
}
