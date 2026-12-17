use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::models::{MasterMedication, PriorityMedication};

/// A priority medication with the medication it names, so the page does not need a second request to
/// say what is prioritised.
#[derive(Serialize)]
pub struct PriorityRow {
    #[serde(flatten)]
    priority: PriorityMedication,
    name: String,
    form: Option<String>,
}

/// The medications this shop prioritises, newest first.
pub async fn index() -> laravel::Result<Json<serde_json::Value>> {
    let priorities = PriorityMedication::query()
        .order_by(PriorityMedication::id.desc())
        .get()
        .await?;

    let masters = if priorities.is_empty() {
        Vec::new()
    } else {
        MasterMedication::query()
            .filter(laravel::db::any(
                priorities
                    .iter()
                    .map(|priority| MasterMedication::id.eq(priority.master_medication_id)),
            ))
            .get()
            .await?
    };

    let rows: Vec<PriorityRow> = priorities
        .into_iter()
        .map(|priority| {
            let master = masters.iter().find(|master| master.id == priority.master_medication_id);

            PriorityRow {
                name: master.map(|master| master.name.clone()).unwrap_or_default(),
                form: master.and_then(|master| master.form.clone()),
                priority,
            }
        })
        .collect();

    let total = rows.len();

    Ok(Json(json!({ "data": rows, "total": total })))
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
pub async fn store(Valid(form): Valid<PriorityForm>) -> laravel::Result<Json<serde_json::Value>> {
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

    Ok(Json(json!({
        "id": priority.id,
        "master_medication_id": priority.master_medication_id,
        "active_from": priority.active_from,
    })))
}

/// Stop prioritising a medication. The row goes; the medication stays.
pub async fn destroy(priority: PriorityMedication) -> laravel::Result<Json<serde_json::Value>> {
    let id = priority.id;

    PriorityMedication::query()
        .filter(PriorityMedication::id.eq(id))
        .delete()
        .await?;

    Ok(Json(json!({ "deleted": true })))
}
