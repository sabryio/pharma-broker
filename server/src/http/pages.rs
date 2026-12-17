/// The page size a list request asks for. The page number comes from the request's `page` query
/// parameter, which `paginate` reads itself.
#[laravel::query]
pub struct PageQuery {
    #[default = 20]
    pub per_page: u64,
}

/// What a list of messages can be narrowed by. Every field is optional: an absent one does not
/// narrow anything.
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

#[cfg(test)]
mod tests {
    use super::page_size;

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
