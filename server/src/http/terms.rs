//! What a post stated, read from the reading it points at.
//!
//! PharmaBridge keeps quantity, unit, price and expiry on its listing row, because there a listing
//! *is* the reading. Here a reading is its own row and a post points at one through `reading_id`, so
//! these are read from the reading rather than copied onto the post: a copy would be the same fact in
//! two places, and the two would drift the first time a reading was corrected.

use laravel::db::AssertSqlSafe;

/// How many, in what, at what price, expiring when - and the words each value was taken from.
///
/// Absent stays absent. A post that stated no price answers `null`, never an empty string: an empty
/// string is a price the shop wrote and left blank, and nothing downstream could tell the two apart.
#[derive(Clone, Default)]
pub struct Terms {
    /// Who read these values: the model, or the fallback reader that runs when the model is not
    /// configured or does not answer. The distinction a screen needs is not "parsed or typed" - nothing
    /// lets a person type these yet - but "read by the model" and "read without one", because the two
    /// are trusted differently and a value with no marker is indistinguishable from a verified one.
    pub reading_source: Option<String>,
    pub quantity: Option<String>,
    pub unit: Option<String>,
    pub price: Option<String>,
    pub expiry: Option<String>,
    pub quantity_text: Option<String>,
    pub unit_text: Option<String>,
    pub price_text: Option<String>,
    pub expiry_text: Option<String>,
}

impl Terms {
    /// Puts all eight fields on a row of an answer, present or not, so a screen reads one shape.
    pub fn insert_into(&self, object: &mut serde_json::Map<String, serde_json::Value>) {
        for (key, value) in [
            ("reading_source", &self.reading_source),
            ("quantity", &self.quantity),
            ("unit", &self.unit),
            ("price", &self.price),
            ("expiry", &self.expiry),
            ("quantity_text", &self.quantity_text),
            ("unit_text", &self.unit_text),
            ("price_text", &self.price_text),
            ("expiry_text", &self.expiry_text),
        ] {
            object.insert(key.to_owned(), serde_json::json!(value));
        }
    }
}

/// The stated terms for a page of posts, keyed by the post's id.
///
/// A post with no reading is not in the map: nothing was read, so nothing was stated.
pub async fn terms_for(table: &str, ids: &[i64]) -> laravel::Result<std::collections::HashMap<i64, Terms>> {
    use std::collections::HashMap;

    let mut stated: HashMap<i64, Terms> = HashMap::new();

    if ids.is_empty() {
        return Ok(stated);
    }

    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let sql = format!(
        "select p.id as post_id, r.source as reading_source, r.quantity, r.unit, r.price, r.expiry, \
                r.quantity_text, r.unit_text, r.price_text, r.expiry_text \
         from {table} p join message_readings r on r.id = p.reading_id \
         where p.id in ({placeholders})"
    );

    let rows = laravel::db::transaction(async |tx| {
        let mut query = tx.query(AssertSqlSafe(sql.clone()));

        for id in ids {
            query = query.bind(*id);
        }

        query.select().await
    })
    .await?;

    for row in rows {
        let post_id = row.try_get::<i64>("post_id")?;

        stated.insert(
            post_id,
            Terms {
                reading_source: row.try_get("reading_source")?,
                quantity: row.try_get("quantity")?,
                unit: row.try_get("unit")?,
                price: row.try_get("price")?,
                expiry: row.try_get("expiry")?,
                quantity_text: row.try_get("quantity_text")?,
                unit_text: row.try_get("unit_text")?,
                price_text: row.try_get("price_text")?,
                expiry_text: row.try_get("expiry_text")?,
            },
        );
    }

    Ok(stated)
}
