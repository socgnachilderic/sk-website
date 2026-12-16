use serde::{Deserialize, Serialize};

use super::{Messages, fill};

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
    /// The day in the language of `messages`: « 16 décembre 2026 »,
    /// “December 16, 2026”.
    pub(crate) fn written(self, messages: &Messages) -> String {
        let month = self
            .month
            .checked_sub(1)
            .and_then(|index| messages.dates.months.get(index as usize))
            .copied()
            .unwrap_or_default();
        let text = fill(messages.dates.day, "day", &self.day.to_string());
        let text = fill(&text, "month", month);
        fill(&text, "year", &self.year.to_string())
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
    use crate::shared::i18n::Lang;

    #[test]
    fn a_day_reads_in_each_language() {
        let day = Date {
            year: 2026,
            month: 12,
            day: 16,
        };
        assert_eq!(day.written(Lang::Fr.messages()), "16 décembre 2026");
        assert_eq!(day.written(Lang::En.messages()), "December 16, 2026");
    }
}
