use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

#[laravel::auth::page(login)]
pub async fn show() -> impl IntoResponse {
    // No `error` in the data: the message comes from the framework's failed-attempt flash, which the
    // template reads with error("email"). Passing an empty string here is what made the branch
    // unreachable, so a wrong password returned a blank form with no explanation.
    view("auth.login", data! {})
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<LoginForm>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .throttle(Limit::per_minute(5))
        .await?;

    Ok(Redirect::intended(crate::http::handlers::welcome::show, ()))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/login"))
}
