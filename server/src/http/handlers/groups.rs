//! The groups on the session, as the gateway knows them today.
//!
//! The chats table stores the name a group had when its first message arrived, and keeps it: an old
//! message must not claim it came from a group called something else. So a group renamed in WhatsApp
//! keeps its old name here until something asks the gateway again. This is that something, and it is a
//! button rather than a background loop because a sync that happens silently is one nobody can tell
//! ran, and a sync that runs on a timer is a network call per minute for a fact that changes monthly.

use laravel::config::Section;
use laravel::prelude::*;
use serde_json::json;

use crate::config::Whatsclaw;
use crate::services::group_sync::{self, Change};

/// Ask the gateway for its groups and write the names that changed.
///
/// A gateway that does not answer is reported as that, with nothing written: "the gateway did not
/// answer" and "the gateway has no groups" are different facts and a sync that reads as an empty shop
/// would be the worse of the two.
pub async fn sync(config: Section<Whatsclaw>) -> laravel::Result<Json<serde_json::Value>> {
    if config.base_url.trim().is_empty() || config.session_key.trim().is_empty() {
        return Ok(Json(json!({
            "asked": false,
            "reason": "No WhatsApp gateway is configured, so there is nothing to ask.",
        })));
    }

    let remote = match group_sync::fetch(&config.base_url, &config.session_key).await {
        Ok(groups) => groups,
        Err(error) => {
            tracing::error!(%error, "the gateway could not be asked for its groups");

            return Ok(Json(json!({
                "asked": false,
                "reason": "The gateway did not answer, so nothing was read and nothing was changed.",
            })));
        }
    };

    let stored = group_sync::stored().await?;
    let report = group_sync::plan(&stored, &remote);
    let written = group_sync::apply(&report).await?;

    // What changed, as sentences a screen can print, in the gateway's order. Only a rename carries
    // words, because only a rename is a fact about a name.
    let changes: Vec<serde_json::Value> = report
        .changes
        .iter()
        .map(|change| match change {
            Change::Renamed { jid, from, to } => json!({
                "kind": "renamed",
                "jid": jid,
                "from": from,
                "to": to,
            }),
            Change::Unchanged { jid } => json!({ "kind": "unchanged", "jid": jid }),
            Change::NameUnknown { jid } => json!({ "kind": "name_unknown", "jid": jid }),
            Change::NotReadYet { jid } => json!({ "kind": "not_read_yet", "jid": jid }),
            Change::NotOnSession { jid } => json!({ "kind": "not_on_session", "jid": jid }),
        })
        .collect();

    Ok(Json(json!({
        "asked": true,
        "on_session": remote.len(),
        // The number the screen says out loud. A sync that corrects six names and reports nothing is a
        // sync nobody can tell ran, so the count is in the answer rather than in a log line.
        "renamed": report.renamed,
        "unchanged": report.unchanged,
        "unknown_name": report.unknown,
        "not_read_yet": report.not_read_yet,
        "not_on_session": report.not_on_session,
        "written": written,
        "changes": changes,
        // A count per group, never a roster: the gateway does not return members.
        "groups": remote.iter().map(|group| json!({
            "jid": group.id,
            "subject": group.subject_name(),
            "participant_count": group.participant_count,
            "kind": group.kind,
        })).collect::<Vec<_>>(),
    })))
}
