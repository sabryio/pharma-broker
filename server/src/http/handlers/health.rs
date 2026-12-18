//! Whether this server is ready to answer.
//!
//! A healthcheck that only proves the process is up lets nginx start proxying to a server that cannot
//! reach Postgres: the page then looks broken rather than unready, and the person running the stack
//! has no way to tell the two apart. So the answer here is the database's, not the process's.

use laravel::prelude::*;
use serde_json::json;

use laravel::db::AssertSqlSafe;

/// 200 when the database answers, 503 when it does not. No session: a probe cannot sign in.
pub async fn show() -> laravel::Result<laravel::http::Response> {
    let reachable = laravel::db::transaction(async |tx| {
        let rows = tx.query(AssertSqlSafe("select 1 as ok".to_owned())).select().await?;

        Ok(!rows.is_empty())
    })
    .await
    .unwrap_or(false);

    if reachable {
        Ok(laravel::http::Response::new((
            laravel::http::StatusCode::OK,
            Json(json!({ "status": "ok", "database": "ok" })),
        )))
    } else {
        Ok(laravel::http::Response::new((
            laravel::http::StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "unready", "database": "unreachable" })),
        )))
    }
}
