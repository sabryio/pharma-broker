//! One spelling, one medication: what a curated alias is for.
//!
//! A post arrives written however the shop wrote it - "اوجمنتين" one day, "Augmentin" the next - and
//! the matcher is asked which open posts belong together. Until this module existed the model was
//! handed the raw spellings, so two posts for one medication looked like two different drugs and the
//! only thing that could join them was the model's own knowledge of brand names. The curation panel
//! collects those spellings; this is what reads them.
//!
//! Resolution happens where the decision is made, not as a filter afterwards: the candidate list the
//! model sees carries the master's name, so the comparison it is asked to make is between medications
//! rather than between the words a shop happened to type.

use std::collections::HashMap;

use laravel::db::AssertSqlSafe;

/// The spelling key two names are compared by: case folded, trimmed, and internal runs of whitespace
/// collapsed to one space. Nothing else - not diacritics, not alef forms - because a normalisation
/// that changes a word is a guess, and a wrong guess here pairs two different medications.
pub fn spelling(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Every curated name and alias, by spelling, pointing at the name of the medication they belong to.
///
/// Read once per run rather than per post: the whole table is a few hundred rows at most, and a lookup
/// per candidate would be a query per post for a map that does not change under the run.
pub async fn canonical_names() -> laravel::Result<HashMap<String, String>> {
    let (masters, aliases) = laravel::db::transaction(async |tx| {
        let masters = tx
            .query(AssertSqlSafe("select id, name from master_medications".to_owned()))
            .select()
            .await?;

        let aliases = tx
            .query(AssertSqlSafe(
                "select alias, master_medication_id from medication_aliases".to_owned(),
            ))
            .select()
            .await?;

        Ok((masters, aliases))
    })
    .await?;

    let mut by_id: HashMap<i64, String> = HashMap::new();
    let mut canonical: HashMap<String, String> = HashMap::new();

    for row in &masters {
        // A master whose own name will not decode is not a resolution this run can make; skipping it
        // leaves the raw spelling in place, which is the safe direction.
        if let (Ok(id), Ok(name)) = (row.try_get::<i64>("id"), row.try_get::<String>("name")) {
            canonical.insert(spelling(&name), name.clone());
            by_id.insert(id, name);
        }
    }

    for row in &aliases {
        if let (Ok(alias), Some(name)) = (
            row.try_get::<String>("alias"),
            row.try_get::<i64>("master_medication_id")
                .ok()
                .and_then(|id| by_id.get(&id)),
        ) {
            canonical.insert(spelling(&alias), name.clone());
        }
    }

    Ok(canonical)
}

/// The curated medication a name belongs to, when the shop has curated it - by its own name or by a
/// spelling it attached to that name. `None` means nothing in the dictionary mentions this name, which
/// is different from "curated to itself": the matcher is allowed to judge an uncurated name, and is not
/// allowed to overrule a shop that has said two names are two different medicines.
pub fn curated<'a>(canonical: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    canonical.get(&spelling(name)).map(String::as_str)
}

/// Two names the shop has curated to two different medications, with both canonical names.
///
/// This is the safety floor under the model, not a rule engine: it fires only where the shop's own
/// dictionary already says these are two different medicines, so refusing is honouring the curation
/// rather than guessing. An uncurated name never reaches it - it resolves to nothing, not to a
/// different master - which is what keeps the "same drug, two spellings nobody curated yet" case with
/// the model, where it belongs.
pub fn different_masters(canonical: &HashMap<String, String>, left: &str, right: &str) -> Option<(String, String)> {
    let left = curated(canonical, left)?;
    let right = curated(canonical, right)?;

    (left != right).then(|| (left.to_owned(), right.to_owned()))
}

/// The curated name for `name`, or the name itself when nothing curates it.
pub fn resolve(canonical: &HashMap<String, String>, name: &str) -> String {
    canonical
        .get(&spelling(name))
        .cloned()
        .unwrap_or_else(|| name.to_owned())
}
