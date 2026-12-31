use serde::{Deserialize, Serialize};

use crate::i18n::{Locale, td_string};

/// A calendar day, as view models carry it: written the same way by the
/// server and the browser, so hydration never disagrees on a date.
/// Ordered by the calendar: its fields go from the year to the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Date {
    pub(crate) year: i32,
    /// 1 to 12.
    pub(crate) month: u32,
    pub(crate) day: u32,
}

impl Date {
    /// The day in `locale`: « 16 décembre 2026 », “December 16, 2026”.
    pub(crate) fn written(self, locale: Locale) -> String {
        td_string!(
            locale,
            dates.day,
            day = self.day,
            month = month_name(locale, self.month),
            year = self.year
        )
        .to_string()
    }

    /// « 16.12 », as tables write a day of the year.
    pub(crate) fn short(self) -> String {
        format!("{:02}.{:02}", self.day, self.month)
    }

    /// « Aujourd'hui », « Hier », or the day written short.
    pub(crate) fn relative(self, today: Self, locale: Locale) -> String {
        match today.epoch_days() - self.epoch_days() {
            0 => td_string!(locale, dates.today).to_owned(),
            1 => td_string!(locale, dates.yesterday).to_owned(),
            _ => self.short(),
        }
    }
}

impl Date {
    /// `YYYY-MM-DD`, as forms send a day.
    pub(crate) fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// The day `days` after 1970-01-01 (before it when negative).
    pub(crate) fn from_epoch_days(days: i64) -> Self {
        // Howard Hinnant's `civil_from_days`.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let day_of_era = z.rem_euclid(146_097);
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;

        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };

        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Self {
            year: i32::try_from(year).unwrap_or(i32::MAX),
            month: u32::try_from(month).unwrap_or(1),
            day: u32::try_from(day).unwrap_or(1),
        }
    }

    /// Days since 1970-01-01.
    pub(crate) fn epoch_days(self) -> i64 {
        // Howard Hinnant's `days_from_civil`.
        let month = i64::from(self.month);
        let year = i64::from(self.year) - i64::from(month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year.rem_euclid(400);
        let day_of_year =
            (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// 0 for Monday to 6 for Sunday.
    pub(crate) fn weekday(self) -> u32 {
        // 1970-01-01 was a Thursday.
        u32::try_from((self.epoch_days() + 3).rem_euclid(7)).unwrap_or(0)
    }
}

/// How many days `month` (1 to 12) has in `year`.
pub(crate) fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The short name of a day of the week, 0 for Monday.
pub(crate) fn weekday_name(locale: Locale, weekday: u32) -> &'static str {
    match weekday {
        0 => td_string!(locale, dates.weekdays.monday),
        1 => td_string!(locale, dates.weekdays.tuesday),
        2 => td_string!(locale, dates.weekdays.wednesday),
        3 => td_string!(locale, dates.weekdays.thursday),
        4 => td_string!(locale, dates.weekdays.friday),
        5 => td_string!(locale, dates.weekdays.saturday),
        _ => td_string!(locale, dates.weekdays.sunday),
    }
}

/// The name of a month, from 1 to 12.
pub(crate) fn month_name(locale: Locale, month: u32) -> &'static str {
    match month {
        1 => td_string!(locale, dates.months.january),
        2 => td_string!(locale, dates.months.february),
        3 => td_string!(locale, dates.months.march),
        4 => td_string!(locale, dates.months.april),
        5 => td_string!(locale, dates.months.may),
        6 => td_string!(locale, dates.months.june),
        7 => td_string!(locale, dates.months.july),
        8 => td_string!(locale, dates.months.august),
        9 => td_string!(locale, dates.months.september),
        10 => td_string!(locale, dates.months.october),
        11 => td_string!(locale, dates.months.november),
        12 => td_string!(locale, dates.months.december),
        _ => "",
    }
}

#[cfg(feature = "ssr")]
impl From<chrono::DateTime<chrono::Utc>> for Date {
    /// The day in UTC, as stored.
    fn from(moment: chrono::DateTime<chrono::Utc>) -> Self {
        use chrono::Datelike;
        Self {
            year: moment.year(),
            month: moment.month(),
            day: moment.day(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_reads_in_each_language() {
        let day = Date {
            year: 2026,
            month: 12,
            day: 16,
        };
        assert_eq!(day.written(Locale::fr), "16 décembre 2026");
        assert_eq!(day.written(Locale::en), "December 16, 2026");
    }

    #[test]
    fn days_are_counted_from_the_epoch_both_ways() {
        for (days, (year, month, day)) in [
            (0, (1970, 1, 1)),
            (-1, (1969, 12, 31)),
            (11_016, (2000, 2, 29)),
            (20_803, (2026, 12, 16)),
            (-25_567, (1900, 1, 1)),
        ] {
            let date = Date { year, month, day };
            assert_eq!(Date::from_epoch_days(days), date);
            assert_eq!(date.epoch_days(), days);
        }
    }

    #[test]
    fn a_calendar_knows_its_weekdays_and_month_lengths() {
        let day = |year, month, day| Date { year, month, day };
        assert_eq!(day(2026, 12, 16).weekday(), 2);
        assert_eq!(day(1990, 12, 10).weekday(), 0);
        assert_eq!(day(2025, 1, 5).weekday(), 6);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2024, 4), 30);
        assert_eq!(day(1990, 3, 7).iso(), "1990-03-07");
    }
}
