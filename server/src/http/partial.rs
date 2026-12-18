//! Reading a list when one row cannot be read.
//!
//! A list used to be all or nothing: the model query decoded the whole result set in one go, so one
//! value the reader refuses - a REAL in a whole-number column, a date where an instant belongs -
//! failed the request and the page printed a single sentence where every row belonged. The person
//! whose job is to review those rows saw nothing, and nothing told them which row was the problem.
//!
//! This reads the rows one at a time and keeps both halves: the rows that decoded, and the ids of the
//! ones that did not. A row that cannot be read is never dropped silently - it is named, so the page
//! can say how many and which, and somebody can go and look.

use laravel::db::{AssertSqlSafe, FromRow};

/// What a list read answered: the rows that decoded, and the ids that did not.
pub struct Partial<T> {
    pub rows: Vec<T>,
    /// The ids of the rows this could not read. A row whose own id will not decode is reported as
    /// `-1` rather than left out: the count is what the page says out loud, and a silent skip is the
    /// other way to be wrong.
    pub failed: Vec<i64>,
}

impl<T> Partial<T> {
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// `?, ?, ?` for an `in (...)` list. SQLite binds one value at a time, so the placeholders are built
/// rather than interpolated: an id is never pasted into SQL as text. Every list that reads a set of
/// rows by id uses this one, so the shape of the clause is stated once.
pub fn placeholders(count: usize) -> String {
    std::iter::repeat_n("?", count).collect::<Vec<_>>().join(", ")
}

/// Read `sql` and decode each row on its own.
///
/// `binds` are the ids the query filters on, in order. The query must select the row's `id` as `id`,
/// which is what a failed row is named by.
pub async fn read<T: FromRow>(sql: String, binds: Vec<i64>) -> laravel::Result<Partial<T>> {
    laravel::db::transaction(async |tx| {
        let mut query = tx.query(AssertSqlSafe(sql.clone()));

        for value in &binds {
            query = query.bind(*value);
        }

        let rows = query.select().await?;

        let mut partial = Partial {
            rows: Vec::with_capacity(rows.len()),
            failed: Vec::new(),
        };

        for row in rows.iter() {
            match T::from_row(row) {
                Ok(value) => partial.rows.push(value),
                Err(_) => partial.failed.push(row.try_get::<i64>("id").unwrap_or(-1)),
            }
        }

        Ok(partial)
    })
    .await
}
