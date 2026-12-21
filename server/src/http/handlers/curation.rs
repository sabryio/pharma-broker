use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::http::paged::{Page, page};
use crate::http::pages::{PageQuery, page_size};
use crate::models::{MasterMedication, MedicationAlias};

/// The master medications, newest first.
///
/// Read row by row: decoding the page as a set made one value the reader refuses cost the whole list,
/// and the curator then saw an empty screen where the shop's medications belong.
pub async fn masters(Query(query): Query<PageQuery>) -> laravel::Result<Json<Page<MasterMedication>>> {
    let masters = page::<MasterMedication>(
        "master_medications",
        None,
        Vec::new(),
        page_size(query.per_page) as i64,
        laravel::pagination::current_page().max(1) as i64,
    )
    .await?;

    Ok(Json(masters))
}

/// The aliases of one master.
pub async fn aliases(
    Query(query): Query<PageQuery>,
    master: MasterMedication,
) -> laravel::Result<Json<Page<MedicationAlias>>> {
    let aliases = page::<MedicationAlias>(
        "medication_aliases",
        Some("master_medication_id = ?"),
        vec![master.id.to_string()],
        page_size(query.per_page) as i64,
        laravel::pagination::current_page().max(1) as i64,
    )
    .await?;

    Ok(Json(aliases))
}

/// What a new master needs: the name the shop uses, and the form when it matters.
#[laravel::input]
#[validate(anyone)]
pub struct MasterForm {
    #[validate(required)]
    pub name: String,
    pub form: Option<String>,
}

pub async fn store_master(
    user: Authenticated<crate::models::User>,
    Valid(form): Valid<MasterForm>,
) -> laravel::Result<Json<serde_json::Value>> {
    let master = create!(MasterMedication {
        name: &form.name,
        form: form.form.clone(),
    })
    .await?;

    // A medication added to the catalogue is a decision about what the shop's data means, so it is
    // recorded with the name rather than only the id: the row it created can be renamed or deleted
    // later, and "medication.created id 41" would not say what was created.
    crate::audit::record(
        Some(user.id as i64),
        "medication.created",
        "master_medication",
        master.id,
        Some(master.name.clone()),
    )
    .await;

    Ok(Json(json!({ "id": master.id, "name": master.name })))
}

/// Rename a master, and change its form when the curator corrects that too.
///
/// The aliases stay where they are: they point at the master by id, so a corrected name keeps every
/// spelling the shop already taught the system. A rename that would make one string mean two
/// medications is refused rather than merged - the name another master already carries answers 409,
/// and so does a spelling attached to a different master.
pub async fn rename_master(
    user: Authenticated<crate::models::User>,
    master: MasterMedication,
    Valid(form): Valid<MasterForm>,
) -> laravel::Result<Json<serde_json::Value>> {
    let name = form.name.trim();
    // What it was called before the change, read before the write: a record that says "renamed" and
    // not what to what explains nothing a year later.
    let previous = master.name.clone();

    if name.is_empty() {
        laravel::abort!(422);
    }

    let taken_by_another_master = MasterMedication::query()
        .filter(MasterMedication::name.eq(name))
        .filter(MasterMedication::id.ne(master.id))
        .exists()
        .await?;

    if taken_by_another_master {
        laravel::abort!(409);
    }

    let spelling_of_another_master = MedicationAlias::query()
        .filter(MedicationAlias::alias.eq(name))
        .filter(MedicationAlias::master_medication_id.ne(master.id))
        .exists()
        .await?;

    if spelling_of_another_master {
        laravel::abort!(409);
    }

    let id = master.id;
    let form_value = form.form.clone();

    laravel::db::transaction(async |tx| {
        let mut query = tx.query(laravel::db::AssertSqlSafe(
            "update master_medications set name = ?, form = ?, updated_at = ? where id = ?",
        ));

        query = query.bind(name.to_owned());

        query = match form_value.clone() {
            Some(value) => query.bind(value),
            None => query.bind(Option::<String>::None),
        };

        // The app's clock with its zone: a zone-less text is read as local time by the browser, so a
        // rename made at 18:38 in Cairo would show as 16:38 the moment a screen reads this column.
        query.bind(laravel::now().timestamp()).bind(id).statement().await?;

        Ok(())
    })
    .await?;

    let renamed = MasterMedication::find_or_fail(id).await?;

    let mut detail = format!("{} → {}", previous, renamed.name);

    if previous == renamed.name {
        detail = format!("{} (form changed)", renamed.name);
    }

    crate::audit::record(
        Some(user.id as i64),
        "medication.renamed",
        "master_medication",
        id,
        Some(detail),
    )
    .await;

    Ok(Json(json!({
        "id": renamed.id,
        "name": renamed.name,
        "form": renamed.form,
    })))
}

/// What a new alias needs: the words, and the master they belong to.
#[laravel::input]
#[validate(anyone)]
pub struct AliasForm {
    #[validate(required)]
    pub alias: String,
    #[validate(required)]
    pub master_medication_id: i64,
}

/// Attach a spelling to a master. An alias belongs to exactly one master, so a spelling already
/// claimed answers 409 rather than moving the word under a different medication.
pub async fn store_alias(
    user: Authenticated<crate::models::User>,
    Valid(form): Valid<AliasForm>,
) -> laravel::Result<Json<serde_json::Value>> {
    let taken = MedicationAlias::query()
        .filter(MedicationAlias::alias.eq(&form.alias))
        .exists()
        .await?;

    if taken {
        laravel::abort!(409);
    }

    let master_exists = MasterMedication::query()
        .filter(MasterMedication::id.eq(form.master_medication_id))
        .exists()
        .await?;

    if !master_exists {
        laravel::abort!(404);
    }

    let alias = create!(MedicationAlias {
        alias: &form.alias,
        master_medication_id: form.master_medication_id,
    })
    .await?;

    // The spelling is the decision: it is what the matcher will read, so the record carries the words
    // rather than the alias row's id.
    crate::audit::record(
        Some(user.id as i64),
        "medication.alias_added",
        "master_medication",
        form.master_medication_id,
        Some(alias.alias.clone()),
    )
    .await;

    Ok(Json(json!({ "id": alias.id, "alias": alias.alias })))
}
