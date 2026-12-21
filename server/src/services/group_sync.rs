//! What the gateway says about the groups on the session, and what changed since we last looked.
//!
//! The chats table keeps the name a group had when its first message arrived, on purpose: rewriting
//! history would make an old message claim it came from a group called something it was not called
//! then. The cost is that a group renamed in WhatsApp keeps its old name here for ever, which reads on
//! a screen as a group that no longer exists. This module is the correction: ask the gateway for the
//! groups on the session, and write only the names that actually changed.
//!
//! Three things it will not do. It will not invent a name: a group whose subject the gateway does not
//! know keeps whatever it has and is counted as unknown, because writing an empty string is what put
//! an unnamed row at the top of the offers list. It will not add a chat row for a group nobody has
//! written in - a group on the session is not a conversation this shop has read, and inserting one
//! would create the same nameless row from the other side. And it will not remove anything: a stored
//! chat the gateway does not list is reported, not deleted, because a gateway that answers a partial
//! list must not be able to erase this shop's history.

use laravel::db::AssertSqlSafe;
use laravel::http::client;
use serde::Deserialize;

/// One group as the gateway reports it: `GET /api/groups`, `GroupInfo` in the gateway's own domain.
///
/// `participant_count` is a count and never a roster: the gateway does not return the members, so a
/// screen must not offer a column where one would go.
#[derive(Debug, Clone, Deserialize)]
pub struct RemoteGroup {
    pub id: String,
    pub subject: Option<String>,
    pub participant_count: Option<u32>,
    pub kind: Option<String>,
    pub parent: Option<String>,
}

impl RemoteGroup {
    /// The subject as a name, or `None` when the gateway has none or sent whitespace. A blank name is
    /// not a name, and treating it as one is how a group becomes "Unknown group" with an empty string
    /// stored where the truth was "nobody told us".
    pub fn subject_name(&self) -> Option<&str> {
        self.subject.as_deref().map(str::trim).filter(|name| !name.is_empty())
    }
}

/// What one sync found, group by group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// The gateway knows a name and it is not the one stored. The only case that writes.
    Renamed {
        jid: String,
        from: Option<String>,
        to: String,
    },
    /// The gateway's name is the one already stored.
    Unchanged { jid: String },
    /// The gateway has no name for this group. Whatever is stored stays; nothing is written.
    NameUnknown { jid: String },
    /// A group on the session with no messages here. Reported, never inserted.
    NotReadYet { jid: String },
    /// A chat this shop has read that the gateway did not list. Reported, never removed.
    NotOnSession { jid: String },
}

/// What the sync did, for a screen to say out loud.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    pub changes: Vec<Change>,
    pub renamed: usize,
    pub unchanged: usize,
    pub unknown: usize,
    pub not_read_yet: usize,
    pub not_on_session: usize,
}

/// Decide what to do, without touching the database: the rule is testable on its own.
///
/// `stored` is what the chats table holds, as `(jid, name)`. The order of the answer is the gateway's,
/// so the screen reads in the order the gateway listed, with the chats it did not mention at the end.
pub fn plan(stored: &[(String, Option<String>)], remote: &[RemoteGroup]) -> Report {
    let mut report = Report::default();

    for group in remote {
        let held = stored.iter().find(|(jid, _)| jid == &group.id);

        let Some((jid, name)) = held else {
            report.not_read_yet += 1;
            report.changes.push(Change::NotReadYet { jid: group.id.clone() });

            continue;
        };

        match group.subject_name() {
            None => {
                report.unknown += 1;
                report.changes.push(Change::NameUnknown { jid: jid.clone() });
            }
            Some(subject) if name.as_deref() == Some(subject) => {
                report.unchanged += 1;
                report.changes.push(Change::Unchanged { jid: jid.clone() });
            }
            Some(subject) => {
                report.renamed += 1;
                report.changes.push(Change::Renamed {
                    jid: jid.clone(),
                    from: name.clone(),
                    to: subject.to_owned(),
                });
            }
        }
    }

    for (jid, _) in stored {
        if !remote.iter().any(|group| &group.id == jid) {
            report.not_on_session += 1;
            report.changes.push(Change::NotOnSession { jid: jid.clone() });
        }
    }

    report
}

/// Ask the gateway for the groups on the session. `Err` is the gateway not answering, which is a fact
/// of its own and not an empty shop.
pub async fn fetch(base_url: &str, session_key: &str) -> Result<Vec<RemoteGroup>, String> {
    let url = format!("{}/api/groups", base_url.trim_end_matches('/'));

    let response = client::get(url)
        .header("x-api-key", session_key)
        .accept_json()
        .await
        .map_err(|error| error.to_string())?;

    if !response.successful() {
        return Err(format!("the gateway answered {}", response.status()));
    }

    response
        .json::<Vec<RemoteGroup>>()
        .map_err(|error| format!("the gateway's list was not readable: {error}"))
}

/// What the chats table holds now, as `(jid, name)`.
pub async fn stored() -> laravel::Result<Vec<(String, Option<String>)>> {
    let rows = laravel::db::transaction(async |tx| {
        let rows = tx
            .query(AssertSqlSafe("select jid, name from chats".to_owned()))
            .select()
            .await?;

        Ok(rows)
    })
    .await?;

    let mut chats = Vec::with_capacity(rows.len());

    for row in &rows {
        chats.push((row.try_get::<String>("jid")?, row.try_get::<Option<String>>("name")?));
    }

    Ok(chats)
}

/// Write the names that changed. Only a `Renamed` writes: a name the gateway does not know is not a
/// name, and an unchanged name is not a change. Running this twice therefore writes nothing the second
/// time, which is the property a sync button needs.
pub async fn apply(report: &Report) -> laravel::Result<usize> {
    let renames: Vec<(String, String)> = report
        .changes
        .iter()
        .filter_map(|change| match change {
            Change::Renamed { jid, to, .. } => Some((jid.clone(), to.clone())),
            _ => None,
        })
        .collect();

    if renames.is_empty() {
        return Ok(0);
    }

    laravel::db::transaction(async |tx| {
        let at = laravel::now().timestamp();

        for (jid, name) in &renames {
            tx.query(AssertSqlSafe(
                "update chats set name = ?, updated_at = ? where jid = ?".to_owned(),
            ))
            .bind(name.clone())
            .bind(at)
            .bind(jid.clone())
            .statement()
            .await?;
        }

        Ok(renames.len())
    })
    .await
}
