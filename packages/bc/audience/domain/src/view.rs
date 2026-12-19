use chrono::{DateTime, NaiveDate, Timelike, Utc};

use crate::{PagePath, Source};

/// A page read, the moment it adds one to its totals. It names no reader
/// and is never kept as such.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageView {
    pub page: PagePath,
    pub source: Source,
    pub at: DateTime<Utc>,
}

impl PageView {
    /// The day it counts for, in UTC.
    pub fn day(&self) -> NaiveDate {
        self.at.date_naive()
    }

    /// The hour it counts for, in UTC: 0 to 23.
    pub fn hour(&self) -> u8 {
        u8::try_from(self.at.hour()).unwrap_or(0)
    }
}

/// How many times a page was read in an hour of a day, from one source
/// family: the only thing ever stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HourlyCount {
    pub day: NaiveDate,
    /// In UTC: 0 to 23.
    pub hour: u8,
    pub page: PagePath,
    pub source: Source,
    pub views: u32,
}
