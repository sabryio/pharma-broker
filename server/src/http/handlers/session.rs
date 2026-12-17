//! Who is signed in.
//!
//! The header used to print a constant name, which is the one thing on a screen that must never be
//! invented: a wrong number gets checked, a wrong name gets believed. So the app asks the server who
//! the session belongs to and prints that, and the only thing it may fall back to is the address the
//! person signed in with - an identity that is true rather than a plausible-looking stand-in.

use laravel::prelude::*;

use crate::models::User;

/// The signed-in user's own name and address, as the session holds them.
pub async fn show(user: Authenticated<User>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": user.name,
        "email": user.email,
    }))
}
