use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::http::partial::{Partial, placeholders, read};
use crate::models::{MasterMedication, PriorityMedication};

/// A priority medication with the medication it names, so the page does not need a second request to
/// say what is prioritised.
///
/// `name` is absent when the medication itself could not be read: the row still exists and the shop
/// still prioritises it, so it is shown with the id it points at rather than dropped or printed blank.
#[derive(Serialize)]
pub struct PriorityRow {
    #[serde(flatten)]
    priority: PriorityMedication,
    name: Option<String>,
    form: Option<String>,
}

/// The medications this shop prioritises, newest first.
///
/// Read row by row, both the priorities and the medications they name: decoding either set in one go
/// made one unreadable value cost the whole list, and the screen then printed a single sentence where
/// every prioritised medication belonged.
pub async fn index() -> laravel::Result<Json<serde_json::Value>> {
    let priorities = read::<PriorityMedication>(
        "select * from priority_medications order by id desc".to_owned(),
        Vec::new(),
    )
    .await?;

    let master_ids: Vec<i64> = priorities
        .rows
        .iter()
        .map(|priority| priority.master_medication_id)
        .collect();

    let masters = if master_ids.is_empty() {
        Partial {
            rows: Vec::new(),
            failed: Vec::new(),
        }
    } else {
        read::<MasterMedication>(
            format!(
                "select * from master_medications where id in ({})",
                placeholders(master_ids.len())
            ),
            master_ids,
        )
        .await?
    };

    let rows: Vec<PriorityRow> = priorities
        .rows
        .into_iter()
        .map(|priority| {
            let master = masters
                .rows
                .iter()
                .find(|master| master.id == priority.master_medication_id);

            PriorityRow {
                name: master.map(|master| master.name.clone()),
                form: master.and_then(|master| master.form.clone()),
                priority,
            }
        })
        .collect();

    // The table's own count, not the number of rows that decoded: a priority this version cannot read
    // is still a priority, and a total that shrinks with a decode failure hides exactly the problem.
    let total = PriorityMedication::query().count().await?;

    Ok(Json(json!({
        "data": rows,
        // Priorities this list could not read, by id. Empty is the normal answer.
        "unreadable": priorities.failed,
        // Medications a shown priority names but this version cannot read. The row stays, with the
        // medication's id, so the page can say which rather than printing a blank name.
        "medications_unreadable": masters.failed,
        "total": total,
    })))
}

/// What the screen sends: the medication, and the date it became a priority when the shop knows one.
#[laravel::input]
#[validate(anyone)]
pub struct PriorityForm {
    #[validate(required)]
    pub master_medication_id: i64,
    /// Absent means "from the beginning" - not "today".
    pub active_from: Option<String>,
}

/// Mark a medication as one this shop prioritises. A medication is prioritised once: marking it
/// again answers 409 rather than writing a second row, and an unknown medication is 404.
pub async fn store(
    user: Authenticated<crate::models::User>,
    Valid(form): Valid<PriorityForm>,
) -> laravel::Result<Json<serde_json::Value>> {
    let master_exists = MasterMedication::query()
        .filter(MasterMedication::id.eq(form.master_medication_id))
        .exists()
        .await?;

    if !master_exists {
        laravel::abort!(404);
    }

    let already = PriorityMedication::query()
        .filter(PriorityMedication::master_medication_id.eq(form.master_medication_id))
        .exists()
        .await?;

    if already {
        laravel::abort!(409);
    }

    let id = form.master_medication_id;
    let active_from = form.active_from.clone();

    // Written as SQL so the value stays a string the database parses: a date the shop typed, or
    // nothing at all, which is the row that means "always prioritised".
    laravel::db::transaction(async |tx| {
        let mut query = tx.query(laravel::db::AssertSqlSafe(
            "insert into priority_medications (master_medication_id, active_from, created_at, updated_at) values (?, ?, ?, ?)",
        ));

        query = query.bind(id);

        query = match active_from.clone() {
            Some(value) => query.bind(value),
            None => query.bind(Option::<String>::None),
        };

        // The app's clock with its zone, for the same reason as everywhere else: `current_timestamp`
        // writes a zone-less text that a browser reads as local time.
        let at = laravel::now().timestamp();

        query.bind(at).bind(at).statement().await?;

        Ok(())
    })
    .await?;

    let priority = PriorityMedication::query()
        .filter(PriorityMedication::master_medication_id.eq(id))
        .first_or_fail()
        .await?;

    // "From the beginning" is a fact about the decision and not a missing date, so the record says it
    // in words rather than leaving an empty field that reads as "nobody knows".
    crate::audit::record(
        Some(user.id as i64),
        "priority.added",
        "master_medication",
        id,
        Some(match priority.active_from {
            Some(from) => format!("prioritised from {from}"),
            None => "prioritised from the beginning".to_owned(),
        }),
    )
    .await;

    Ok(Json(json!({
        "id": priority.id,
        "master_medication_id": priority.master_medication_id,
        "active_from": priority.active_from,
    })))
}

/// Stop prioritising a medication. The row goes; the medication stays.
pub async fn destroy(
    user: Authenticated<crate::models::User>,
    priority: PriorityMedication,
) -> laravel::Result<Json<serde_json::Value>> {
    let id = priority.id;
    // The medication, not the priority row: the row is gone after this, and the medication is what a
    // reader would look up.
    let master_medication_id = priority.master_medication_id;

    PriorityMedication::query()
        .filter(PriorityMedication::id.eq(id))
        .delete()
        .await?;

    crate::audit::record(
        Some(user.id as i64),
        "priority.removed",
        "master_medication",
        master_medication_id,
        None,
    )
    .await;

    Ok(Json(json!({ "deleted": true })))
}
