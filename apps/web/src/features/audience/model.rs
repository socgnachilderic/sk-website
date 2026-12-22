use serde::{Deserialize, Serialize};

use crate::shared::i18n::Moment;

/// The traffic around a period, as the server counts it: hours in UTC,
/// which the browser sorts into its own days (see `Series`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TrafficView {
    /// Every hour pages were read, over the period, the one before and a
    /// day more on each side for the time zones; in order.
    pub(crate) slots: Vec<SlotView>,
    /// Visits per source family (`search`, `social`, `direct`, `referral`)
    /// over the period.
    pub(crate) sources: Vec<(String, u32)>,
    /// The most read pages over the period, by path without the language.
    pub(crate) pages: Vec<(String, u32)>,
}

/// An hour pages were read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SlotView {
    /// The start of the hour.
    pub(crate) at: Moment,
    pub(crate) views: u32,
    pub(crate) visits: u32,
}

#[cfg(feature = "ssr")]
impl TrafficView {
    pub(crate) fn new(
        around: &audience_application::TrafficReport,
        period: &audience_application::TrafficReport,
    ) -> Self {
        use chrono::{NaiveTime, TimeDelta};

        Self {
            slots: around
                .slots
                .iter()
                .map(|slot| SlotView {
                    at: Moment::from(
                        slot.day.and_time(NaiveTime::MIN).and_utc()
                            + TimeDelta::hours(i64::from(slot.hour)),
                    ),
                    views: slot.views,
                    visits: slot.visits,
                })
                .collect(),
            sources: period
                .sources
                .iter()
                .map(|(source, visits)| (source.code().to_owned(), *visits))
                .collect(),
            pages: period.pages.clone(),
        }
    }
}
