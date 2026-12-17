use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::http::pages::{PageQuery, page_size};
use crate::models::{Chat, Participant};

/// The people who write the messages this shop reads.
pub async fn participants(
    Query(query): Query<PageQuery>,
) -> laravel::Result<Json<Paginator<Participant>>> {
    let people = Participant::query()
        .order_by(Participant::id.desc())
        .paginate(page_size(query.per_page))
        .await?;

    Ok(Json(people))
}

/// The conversations, with the name the gateway knew when the message arrived.
pub async fn chats(Query(query): Query<PageQuery>) -> laravel::Result<Json<Paginator<Chat>>> {
    let chats = Chat::query()
        .order_by(Chat::id.desc())
        .paginate(page_size(query.per_page))
        .await?;

    Ok(Json(chats))
}
