use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use crate::State;

/// How an account stands in the discussions. Nothing is kept about one that
/// never wrote: it starts as a newcomer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commenter {
    pub account: Uuid,
    /// Since when its comments are published at once: the owner accepted
    /// one.
    pub trusted_at: Option<DateTime<Utc>>,
    pub blocked_at: Option<DateTime<Utc>>,
    /// Whether it wants no email about the answers it gets.
    pub refuses_news: bool,
}

impl Commenter {
    /// How many comments an account may write in [`Commenter::WINDOW`].
    pub const MOST: usize = 10;
    pub const WINDOW: TimeDelta = TimeDelta::hours(1);

    pub fn newcomer(account: Uuid) -> Self {
        Self {
            account,
            trusted_at: None,
            blocked_at: None,
            refuses_news: false,
        }
    }

    pub fn is_blocked(&self) -> bool {
        self.blocked_at.is_some()
    }

    /// Where the next comment of this account goes.
    pub fn next_state(&self) -> State {
        if self.trusted_at.is_some() {
            State::Published
        } else {
            State::Waiting
        }
    }

    /// When an account may write again, given when it wrote what it did
    /// within the last hour; `None` when it may now.
    pub fn may_write_from(written: &[DateTime<Utc>], now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let mut recent: Vec<_> = written
            .iter()
            .copied()
            .filter(|at| *at + Self::WINDOW > now)
            .collect();
        recent.sort_unstable();
        // The oldest of the last ten leaves the hour first.
        let first = recent.len().checked_sub(Self::MOST)?;
        Some(recent[first] + Self::WINDOW)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_eleventh_comment_of_the_hour_waits_for_the_first_to_leave_it() {
        let now = Utc::now();
        let written: Vec<_> = (0..10).map(|n| now - TimeDelta::minutes(50 - n)).collect();

        assert_eq!(Commenter::may_write_from(&written[1..], now), None);
        assert_eq!(
            Commenter::may_write_from(&written, now),
            Some(now + TimeDelta::minutes(10))
        );
        assert_eq!(
            Commenter::may_write_from(&written, now + TimeDelta::minutes(10)),
            None
        );
    }

    #[test]
    fn a_newcomer_waits_until_trusted() {
        let mut commenter = Commenter::newcomer(Uuid::nil());
        assert_eq!(commenter.next_state(), State::Waiting);

        commenter.trusted_at = Some(Utc::now());
        assert_eq!(commenter.next_state(), State::Published);
    }
}
