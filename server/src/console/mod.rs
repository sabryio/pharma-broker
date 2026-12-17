mod create_user;
mod inspire;
mod schema_check;
mod sweep_webhooks;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    // Every thirty seconds: a delivery stored and then abandoned is a message nobody will read.
    schedule.command("webhooks:sweep").every_thirty_seconds();
}
