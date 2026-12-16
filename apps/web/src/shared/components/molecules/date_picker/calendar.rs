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

/// What the sheet shows: the days of a month, the months of a year, or a
/// page of years.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum View {
    Days,
    Months,
    Years,
}

/// The key of the cell holding `day` in `view`, as its `data-cell` gives
/// it.
pub(super) fn cell_key(day: Date, view: View) -> String {
    match view {
        View::Days => day.iso(),
        View::Months => day.month.to_string(),
        View::Years => day.year.to_string(),
    }
}

/// How many years a page of years holds, four to a row.
pub(super) const YEARS_PER_PAGE: i32 = 20;

/// The first year of the page holding `year`.
pub(super) fn first_of_page(year: i32) -> i32 {
    year - year.rem_euclid(YEARS_PER_PAGE)
}

/// Whether `date`'s month and year come after `latest`'s.
pub(super) fn month_after(date: Date, latest: Option<Date>) -> bool {
    latest.is_some_and(|latest| (date.year, date.month) > (latest.year, latest.month))
}

/// How many cells a key moves in a grid `columns` wide, if it moves.
pub(super) fn step_of_key(key: &str, columns: i32) -> Option<i32> {
    match key {
        "ArrowLeft" => Some(-1),
        "ArrowRight" => Some(1),
        "ArrowUp" => Some(-columns),
        "ArrowDown" => Some(columns),
        _ => None,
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
    fn years_come_by_pages_of_twenty() {
        assert_eq!(first_of_page(1996), 1980);
        assert_eq!(first_of_page(2000), 2000);
        assert_eq!(first_of_page(2019), 2000);
    }

    #[test]
    fn a_month_is_after_another_by_year_then_month() {
        let latest = Some(date(2026, 12, 16));
        assert!(!month_after(date(2026, 12, 31), latest));
        assert!(month_after(date(2027, 1, 1), latest));
        assert!(!month_after(date(2030, 1, 1), None));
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
