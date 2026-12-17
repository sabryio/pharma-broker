use laravel::prelude::*;
use serde_json::json;

use crate::models::MatchWeight;

/// What the matcher scores with, in the order the table holds them.
pub async fn index() -> laravel::Result<Json<serde_json::Value>> {
    let weights = MatchWeight::query().order_by(MatchWeight::id.asc()).get().await?;

    Ok(Json(json!({ "data": weights, "total": weights.len() })))
}

/// What a curator sends: the new value for one factor.
#[laravel::input]
#[validate(anyone)]
pub struct WeightForm {
    #[validate(required)]
    pub weight: i64,
}

/// Change how much one factor can add to a score. The factor itself is fixed: it is the name the
/// matcher reads, not a label a screen can rewrite.
pub async fn update(weight: MatchWeight, Valid(form): Valid<WeightForm>) -> laravel::Result<Json<serde_json::Value>> {
    if !(0..=100).contains(&form.weight) {
        laravel::abort!(422);
    }

    let id = weight.id;
    let value = form.weight;

    laravel::db::transaction(async |tx| {
        tx.query(laravel::db::AssertSqlSafe(
            "update match_weights set weight = ?, updated_at = ? where id = ?",
        ))
        .bind(value)
        // The app's clock with its zone, for the same reason as everywhere else.
        .bind(laravel::now().timestamp())
        .bind(id)
        .statement()
        .await?;

        Ok(())
    })
    .await?;

    let updated = MatchWeight::find_or_fail(id).await?;

    Ok(Json(json!({
        "id": updated.id,
        "factor": updated.factor,
        "weight": updated.weight,
    })))
}
