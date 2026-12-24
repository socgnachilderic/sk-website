//! The trash empties itself: what has waited [`Shelf::TRASH_DAYS`] days in
//! it is deleted for good, by the site, and the journal says so.
//!
//! [`Shelf::TRASH_DAYS`]: sk_kernel::Shelf::TRASH_DAYS

use std::time::Duration;

use super::AppState;

/// How often the trash is looked at: a day late at most matters little, an
/// hour keeps the promise to the day.
const EVERY: Duration = Duration::from_hours(1);

/// Empties the trash of what is due, at start-up then every hour, for as
/// long as the server runs.
pub async fn empty_trash_on_time(state: AppState) {
    let mut ticks = tokio::time::interval(EVERY);
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        ticks.tick().await;
        state.purge_trash().await;
    }
}
