mod handle_inertia_requests;
mod whatsclaw_signature;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use whatsclaw_signature::verify_whatsclaw_signature;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
