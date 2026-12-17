use laravel::console::{Console, command};

/// Give back deliveries whose work never finished.
///
/// Runs on the schedule every thirty seconds. Without it, a delivery stored just before the process
/// died is a message that exists and is never read, and nothing in the app can tell that apart from
/// one that was read into nothing.
#[command("webhooks:sweep")]
pub async fn sweep_webhooks(console: &mut Console) -> laravel::Result<()> {
    let taken = crate::http::handlers::whatsclaw_webhooks::sweep().await?;

    if taken > 0 {
        console.info(format!("took {taken} unfinished delivery(ies) back"));
    }

    Ok(())
}
