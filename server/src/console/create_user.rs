use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create the operator who signs in. The password is hashed by the model's password column.
///
/// Headless use reads the password from an environment variable rather than an argument, so it
/// never lands in a shell history or a process list.
#[command("user:create")]
pub async fn create_user(
    /// The user's name.
    #[arg(long)]
    name: Option<String>,
    /// Their email address.
    #[arg(long)]
    email: Option<String>,
    /// The variable to read the password from when there is no terminal to prompt at.
    #[arg(long, value_name = "VARIABLE", default_value = "PHARMA_USER_PASSWORD")]
    password_env: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let name = match name {
        Some(name) => name,
        None => console.ask("The user's name").required(true).await?,
    };

    let email = match email {
        Some(email) => email,
        None => console.ask("Their email address").required(true).await?,
    };

    let password = match std::env::var(&password_env) {
        Ok(password) => password,
        Err(_) => console.password("Choose a password").required(true).await?,
    };

    let user = create!(User {
        name: &name,
        email: &email,
        email_verified_at: laravel::now(),
        password: password.as_str(),
    })
    .await?;

    console.info(format!("Created {} <{}>.", user.name, user.email));

    Ok(())
}
