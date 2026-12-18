/// The page size a list request asks for. The page number comes from the request's `page` query
/// parameter, which `paginate` reads itself.
#[laravel::query]
pub struct PageQuery {
    #[default = 20]
    pub per_page: u64,
}

/// What any list can be narrowed by: a page size and, when the screen offers chips, a status.
#[laravel::query]
pub struct ListQuery {
    #[default = 20]
    pub per_page: u64,
    /// Absent or `all` narrows nothing. Any other value is the caller's to validate against its own
    /// enum, because each list has its own statuses.
    #[default]
    pub status: String,
    /// Only the posts read from one message. Empty narrows nothing. It is a string here and parsed by
    /// the caller, because a query string is text and a bad one should answer 422 rather than 500.
    #[default]
    pub message_id: String,
}

impl ListQuery {
    /// The message to narrow to, or nothing when the page asked for every message's posts.
    pub fn message_id(&self) -> Option<Option<i64>> {
        match self.message_id.trim() {
            "" => Some(None),
            other => other.parse::<i64>().ok().map(Some),
        }
    }
}

impl ListQuery {
    /// The status to filter by, or nothing when the page asked for everything.
    pub fn status(&self) -> laravel::Result<Option<&str>> {
        match self.status.as_str() {
            "" | "all" => Ok(None),
            other => Ok(Some(other)),
        }
    }
}

/// What a list of messages can be narrowed by. Every field is optional: an absent one does not
/// narrow anything.
#[laravel::query]
pub struct SeriesQuery {
    /// The zone the series is bucketed in, as an IANA name. Empty means UTC.
    #[default]
    pub tz: String,
}

#[laravel::query]
pub struct MessageQuery {
    #[default = 20]
    pub per_page: u64,
    /// Matched against the message body and the chat it came from.
    #[default]
    pub search: String,
    /// `all`, `processed`, `unprocessed` or `error`.
    #[default]
    pub status: String,
    /// Inclusive lower bound on the time the message was stored, as an ISO date.
    #[default]
    pub from: String,
    /// Inclusive upper bound on the same.
    #[default]
    pub to: String,
    /// `asc` puts the oldest first; anything else keeps the newest first.
    #[default]
    pub sort: String,
}

/// Rows per page, held to what one screen can use. Every list route reads its page size through
/// this, so the cap is stated once.
pub fn page_size(requested: u64) -> u64 {
    requested.clamp(1, 100)
}

/// The number of the last page a list of `total` rows fills at `per_page` rows each. A list with no
/// rows still has one page, so the page control never offers page zero.
pub fn last_page(total: u64, per_page: u64) -> u64 {
    total.div_ceil(per_page).max(1)
}

#[cfg(test)]
mod tests {
    use super::{last_page, page_size};

    /// Red if the ceiling stops rounding up: the last, partly filled page would be missing.
    #[test]
    fn counts_the_page_a_partly_filled_last_row_set_lands_on() {
        assert_eq!(last_page(0, 20), 1);
        assert_eq!(last_page(20, 20), 1);
        assert_eq!(last_page(21, 20), 2);
        assert_eq!(last_page(41, 20), 3);
    }

    /// Red if the clamp is dropped or widened: a zero would ask the database for a page it cannot
    /// fetch, and an unbounded value would put every row on one response.
    #[test]
    fn holds_the_page_size_between_one_and_a_hundred() {
        assert_eq!(page_size(0), 1);
        assert_eq!(page_size(20), 20);
        assert_eq!(page_size(100), 100);
        assert_eq!(page_size(500), 100);
    }
}
