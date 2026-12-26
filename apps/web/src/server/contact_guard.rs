//! Keeps the contact form from being flooded: a few messages an hour from
//! the same place. Counted in memory only, and forgotten within the hour.

use std::net::{IpAddr, Ipv6Addr};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use moka::future::Cache;

const MOST_AN_HOUR: usize = 5;
/// How many places are remembered at once.
const PLACES: u64 = 10_000;

/// Counts the messages sent from each place.
#[derive(Debug, Clone)]
pub(crate) struct ContactGuard {
    sent: Cache<IpAddr, Arc<AtomicUsize>>,
}

impl Default for ContactGuard {
    fn default() -> Self {
        Self {
            sent: Cache::builder()
                .max_capacity(PLACES)
                .time_to_live(Duration::from_hours(1))
                .build(),
        }
    }
}

impl ContactGuard {
    /// Counts one more message from `origin`, and says whether it may pass.
    /// An unknown origin passes: the limit per email address still holds.
    pub(crate) async fn admits(&self, origin: Option<IpAddr>) -> bool {
        let Some(origin) = origin else {
            return true;
        };

        let sent = self
            .sent
            .get_with(place(origin), async { Arc::default() })
            .await;
        sent.fetch_add(1, Ordering::Relaxed) < MOST_AN_HOUR
    }
}

/// An IPv6 subscriber holds a whole /64: it counts as one place.
fn place(origin: IpAddr) -> IpAddr {
    match origin {
        IpAddr::V4(_) => origin,
        IpAddr::V6(address) => {
            let [a, b, c, d, ..] = address.segments();
            IpAddr::V6(Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_place_sends_a_few_messages_an_hour() {
        let guard = ContactGuard::default();
        let from = |address: &str| Some(address.parse().expect("an address"));

        for last in 0..MOST_AN_HOUR {
            assert!(guard.admits(from(&format!("2001:db8::{last}"))).await);
        }

        assert!(!guard.admits(from("2001:db8::ffff")).await);
        assert!(guard.admits(from("2001:db8:0:1::1")).await);
        assert!(guard.admits(from("203.0.113.7")).await);
        assert!(guard.admits(None).await);
    }
}
