use laravel::prelude::*;

use crate::http::paged::{Page, page};
use crate::http::pages::{PageQuery, page_size};
use crate::models::{Chat, Participant};

/// The people who write the messages this shop reads.
///
/// Read row by row: one value the reader refuses used to fail the whole page, and the screen then
/// said the shop knows nobody.
pub async fn participants(Query(query): Query<PageQuery>) -> laravel::Result<Json<Page<Participant>>> {
    let people = page::<Participant>(
        "participants",
        None,
        Vec::new(),
        page_size(query.per_page) as i64,
        laravel::pagination::current_page().max(1) as i64,
    )
    .await?;

    Ok(Json(people))
}

/// The conversations, with the name the gateway knew when the message arrived.
pub async fn chats(Query(query): Query<PageQuery>) -> laravel::Result<Json<Page<Chat>>> {
    let chats = page::<Chat>(
        "chats",
        None,
        Vec::new(),
        page_size(query.per_page) as i64,
        laravel::pagination::current_page().max(1) as i64,
    )
    .await?;

    Ok(Json(chats))
}
