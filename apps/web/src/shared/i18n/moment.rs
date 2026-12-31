use serde::{Deserialize, Serialize};

use super::Date;

/// An instant, in milliseconds since 1970-01-01 UTC: the server only ever
/// handles UTC, and the browser shows it in its own time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Moment(pub(crate) i64);

/// A moment as a clock shows it: the day, the hour and the minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Clock {
    pub(crate) day: Date,
    pub(crate) hour: u32,
    pub(crate) minute: u32,
}

impl Clock {
    /// « 09:05 ».
    pub(crate) fn time(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

impl Moment {
    /// The present moment, by the browser's clock or the server's.
    #[cfg(feature = "hydrate")]
    pub(crate) fn now() -> Self {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "milliseconds since 1970 fit an i64 for ages"
        )]
        Self(js_sys::Date::now() as i64)
    }

    /// The present moment, by the browser's clock or the server's.
    #[cfg(not(feature = "hydrate"))]
    pub(crate) fn now() -> Self {
        let since = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        Self(i64::try_from(since.as_millis()).unwrap_or(i64::MAX))
    }

    /// The moment in UTC.
    pub(crate) fn utc(self) -> Clock {
        self.shifted(0)
    }

    /// The moment in the browser's time zone; in UTC on the server, which
    /// knows no reader's zone. Show it once hydrated (see `Moment::shown`),
    /// so that the page the server sent and the first browser render agree.
    pub(crate) fn local(self) -> Clock {
        self.shifted(self.offset_minutes())
    }

    /// `2026-12-18T09:12Z`, for a `<time>` element.
    pub(crate) fn iso(self) -> String {
        let clock = self.utc();
        format!("{}T{}Z", clock.day.iso(), clock.time())
    }

    /// `local` once `hydrated`, `utc` before.
    pub(crate) fn shown(self, hydrated: bool) -> Clock {
        if hydrated { self.local() } else { self.utc() }
    }

    /// The browser's offset from UTC at this moment, in minutes east; 0 on
    /// the server.
    #[cfg(feature = "hydrate")]
    pub(crate) fn offset_minutes(self) -> i64 {
        #[allow(
            clippy::cast_precision_loss,
            reason = "milliseconds since 1970 stay far below 2^53"
        )]
        let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(self.0 as f64));
        #[allow(
            clippy::cast_possible_truncation,
            reason = "an offset is a few hundred minutes"
        )]
        let offset = -(date.get_timezone_offset() as i64);
        offset
    }

    #[cfg(not(feature = "hydrate"))]
    #[allow(clippy::unused_self, reason = "the browser's version reads the moment")]
    pub(crate) fn offset_minutes(self) -> i64 {
        0
    }

    fn shifted(self, minutes: i64) -> Clock {
        let at = self.0 + minutes * MINUTE;
        let within = at.rem_euclid(DAY) / MINUTE;
        Clock {
            day: Date::from_epoch_days(at.div_euclid(DAY)),
            hour: u32::try_from(within / 60).unwrap_or(0),
            minute: u32::try_from(within % 60).unwrap_or(0),
        }
    }
}

#[cfg(feature = "ssr")]
impl From<Moment> for chrono::DateTime<chrono::Utc> {
    fn from(moment: Moment) -> Self {
        // What no calendar holds comes from no page of ours.
        Self::from_timestamp_millis(moment.0).unwrap_or_default()
    }
}

#[cfg(feature = "ssr")]
impl From<chrono::DateTime<chrono::Utc>> for Moment {
    fn from(moment: chrono::DateTime<chrono::Utc>) -> Self {
        Self(moment.timestamp_millis())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_reads_as_a_utc_clock() {
        // 2026-12-18T09:12:00Z.
        let clock = Moment(1_797_585_120_000).utc();
        assert_eq!(
            (clock.day.year, clock.day.month, clock.day.day),
            (2026, 12, 18)
        );
        assert_eq!(clock.time(), "09:12");
    }

    #[test]
    fn a_shift_can_cross_midnight() {
        let clock = Moment(1_797_585_120_000).shifted(15 * 60);
        assert_eq!((clock.day.day, clock.time()), (19, "00:12".to_owned()));
        let before = Moment(0).shifted(-30);
        assert_eq!((before.day.year, before.time()), (1969, "23:30".to_owned()));
    }
}
