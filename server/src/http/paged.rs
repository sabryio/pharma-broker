//! A paginated list read row by row, so one unreadable row costs that row and not the page.
//!
//! The count comes from the table, the ids come from the page, and the rows are decoded one at a
//! time. The ids that would not decode go back with the answer, because a page that says "two rows
//! could not be read" and gives no way to reach them is a dead end with a label on it.

use laravel::db::{AssertSqlSafe, FromRow};
use serde::Serialize;

/// What a page of a list answers: the rows, the ids that could not be read, and the page arithmetic.
#[derive(Serialize)]
pub struct Page<T> {
    pub data: Vec<T>,
    /// Ids the server could not decode. Empty is the normal answer.
    pub unreadable: Vec<i64>,
    pub total: i64,
    pub per_page: i64,
    pub current_page: i64,
    pub last_page: i64,
}

/// Read one page of `table`, filtered by `filter` (a `where` fragment with `?` binds), newest first.
///
/// `table` is a name from this codebase rather than user input, and the filter is built by the
/// caller; no id or name from a request is ever pasted into the SQL.
pub async fn page<T: FromRow>(
    table: &str,
    filter: Option<&str>,
    binds: Vec<String>,
    per_page: i64,
    current_page: i64,
) -> laravel::Result<Page<T>> {
    let where_clause = match filter {
        Some(clause) => format!(" where {clause}"),
        None => String::new(),
    };

    let count_sql = format!("select count(*) as total from {table}{where_clause}");
    let page_sql = format!("select id from {table}{where_clause} order by id desc limit ? offset ?");
    let offset = (current_page - 1) * per_page;

    let (total, ids) = laravel::db::transaction(async |tx| {
        let mut counted = tx.query(AssertSqlSafe(count_sql.clone()));

        for value in &binds {
            counted = counted.bind(value.clone());
        }

        let total: i64 = counted
            .select()
            .await?
            .first()
            .map(|row| row.try_get::<i64>("total"))
            .transpose()?
            .unwrap_or(0);

        let mut paged = tx.query(AssertSqlSafe(page_sql.clone()));

        for value in &binds {
            paged = paged.bind(value.clone());
        }

        let rows = paged.bind(per_page).bind(offset).select().await?;

        let ids: Vec<i64> = rows
            .iter()
            .map(|row| row.try_get::<i64>("id"))
            .collect::<laravel::Result<Vec<_>>>()?;

        Ok((total, ids))
    })
    .await?;

    // One row at a time, in the page's own order: decoding the page as a set is what turned one bad
    // value into an empty screen, and reading them one by one also keeps the order the query chose
    // rather than whatever order the second read happens to return.
    let mut data = Vec::with_capacity(ids.len());
    let mut unreadable = Vec::new();

    for id in ids {
        let read = crate::http::partial::read::<T>(format!("select * from {table} where id = ?"), vec![id]).await?;

        match read.rows.into_iter().next() {
            Some(row) => data.push(row),
            None => unreadable.push(id),
        }
    }

    Ok(Page {
        data,
        unreadable,
        total,
        per_page,
        current_page,
        last_page: last_page(total, per_page),
    })
}

fn last_page(total: i64, per_page: i64) -> i64 {
    if per_page <= 0 {
        return 1;
    }

    ((total + per_page - 1) / per_page).max(1)
}
