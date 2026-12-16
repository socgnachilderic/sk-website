//! The arithmetic of a calendar sheet, apart from what draws it.

use crate::shared::i18n::{Date, days_in_month};

/// Today, in the visitor's clock; `None` on the server, where the calendar
/// is never open.
#[allow(
    clippy::unnecessary_wraps,
    reason = "`None` on the server, which has no visitor's clock"
)]
pub(crate) fn today() -> Option<Date> {
    #[cfg(feature = "hydrate")]
    {
        let now = js_sys::Date::new_0();
        // The offset is in minutes, positive west of UTC.
        let local_minutes = now.get_time() / 60_000.0 - now.get_timezone_offset();
        #[allow(
            clippy::cast_possible_truncation,
            reason = "days since 1970 fit an i64"
        )]
        Some(Date::from_epoch_days(
            (local_minutes / 1_440.0).floor() as i64
        ))
    }
    #[cfg(not(feature = "hydrate"))]
    None
}

/// The same day of another month, kept within that month.
pub(super) fn shifted(date: Date, months: i32) -> Date {
    let index = date.year * 12 + i32::try_from(date.month).unwrap_or(1) - 1 + months;
    let year = index.div_euclid(12);
    let month = u32::try_from(index.rem_euclid(12)).unwrap_or(0) + 1;
    Date {
        year,
        month,
        day: date.day.min(days_in_month(year, month)),
    }
}

/// The 42 days of a six-week sheet for the month of `date`, from Monday.
pub(super) fn sheet(date: Date) -> Vec<Date> {
    let first = Date { day: 1, ..date };
    let start = first.epoch_days() - i64::from(first.weekday());
    (0..42)
        .map(|offset| Date::from_epoch_days(start + offset))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> Date {
        Date { year, month, day }
    }

    #[test]
    fn a_month_away_keeps_the_day_within_the_month() {
        assert_eq!(shifted(date(2024, 1, 31), 1), date(2024, 2, 29));
        assert_eq!(shifted(date(2024, 12, 15), 1), date(2025, 1, 15));
        assert_eq!(shifted(date(2024, 1, 15), -13), date(2022, 12, 15));
    }

    #[test]
    fn a_sheet_starts_on_a_monday_and_holds_the_whole_month() {
        let days = sheet(date(2025, 1, 15));
        assert_eq!(days[0], date(2024, 12, 30));
        assert_eq!(days[0].weekday(), 0);
        assert!(days.contains(&date(2025, 1, 31)));
        assert_eq!(days.len(), 42);
    }
}
