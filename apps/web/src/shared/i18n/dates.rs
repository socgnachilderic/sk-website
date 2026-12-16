use serde::{Deserialize, Serialize};

use crate::i18n::{Locale, td_string};

/// A calendar day, as view models carry it: written the same way by the
/// server and the browser, so hydration never disagrees on a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
}

/// The name of a month, from 1 to 12.
fn month_name(locale: Locale, month: u32) -> &'static str {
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
}
