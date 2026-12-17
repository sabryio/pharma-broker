use laravel::model::create;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde_json::json;

use crate::http::pages::{PageQuery, page_size};
use crate::models::{MasterMedication, MedicationAlias};

/// The master medications, newest first.
pub async fn masters(
    Query(query): Query<PageQuery>,
) -> laravel::Result<Json<Paginator<MasterMedication>>> {
    let masters = MasterMedication::query()
        .order_by(MasterMedication::id.desc())
        .paginate(page_size(query.per_page))
        .await?;

    Ok(Json(masters))
}

/// The aliases of one master.
pub async fn aliases(
    Query(query): Query<PageQuery>,
    master: MasterMedication,
) -> laravel::Result<Json<Paginator<MedicationAlias>>> {
    let aliases = MedicationAlias::query()
        .filter(MedicationAlias::master_medication_id.eq(master.id))
        .order_by(MedicationAlias::id.desc())
        .paginate(page_size(query.per_page))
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
    Valid(form): Valid<MasterForm>,
) -> laravel::Result<Json<serde_json::Value>> {
    let master = create!(MasterMedication {
        name: &form.name,
        form: form.form.clone(),
    })
    .await?;

    Ok(Json(json!({ "id": master.id, "name": master.name })))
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
pub async fn store_alias(Valid(form): Valid<AliasForm>) -> laravel::Result<Json<serde_json::Value>> {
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

    Ok(Json(json!({ "id": alias.id, "alias": alias.alias })))
}
