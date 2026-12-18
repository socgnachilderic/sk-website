use std::fmt;
use std::str::FromStr;

use crate::ValidationError;

/// A month of a year: when a project started or ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    year: u16,
    month: u8,
}

impl YearMonth {
    /// # Errors
    ///
    /// [`ValidationError::InvalidMonth`] when `month` is not 1 to 12 or the
    /// year is not plausible.
    pub fn new(year: u16, month: u8) -> Result<Self, ValidationError> {
        if (1..=12).contains(&month) && (1970..=2200).contains(&year) {
            Ok(Self { year, month })
        } else {
            Err(ValidationError::InvalidMonth {
                value: format!("{year}-{month:02}"),
            })
        }
    }

    pub fn year(self) -> u16 {
        self.year
    }

    pub fn month(self) -> u8 {
        self.month
    }
}

impl FromStr for YearMonth {
    type Err = ValidationError;

    /// Reads `YYYY-MM`.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = || ValidationError::InvalidMonth {
            value: value.to_owned(),
        };
        let (year, month) = value.trim().split_once('-').ok_or_else(invalid)?;
        if year.len() != 4 || month.len() != 2 {
            return Err(invalid());
        }
        Self::new(
            year.parse().map_err(|_| invalid())?,
            month.parse().map_err(|_| invalid())?,
        )
        .map_err(|_| invalid())
    }
}

impl fmt::Display for YearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:02}", self.year, self.month)
    }
}

/// When a project ran: from a month, to a month or still going.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    start: YearMonth,
    end: Option<YearMonth>,
}

impl Period {
    /// # Errors
    ///
    /// [`ValidationError::PeriodBackwards`] when `end` comes before `start`.
    pub fn new(start: YearMonth, end: Option<YearMonth>) -> Result<Self, ValidationError> {
        if let Some(end) = end
            && end < start
        {
            return Err(ValidationError::PeriodBackwards {
                start: start.to_string(),
                end: end.to_string(),
            });
        }
        Ok(Self { start, end })
    }

    pub fn start(self) -> YearMonth {
        self.start
    }

    /// `None` while the project goes on.
    pub fn end(self) -> Option<YearMonth> {
        self.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_month() {
        let month: YearMonth = "2025-03".parse().expect("a month");
        assert_eq!((month.year(), month.month()), (2025, 3));
        assert_eq!(month.to_string(), "2025-03");
    }

    #[test]
    fn rejects_what_is_not_a_month() {
        for value in ["2025-13", "2025-00", "2025-3", "25-03", "2025", "march"] {
            assert!(value.parse::<YearMonth>().is_err(), "{value}");
        }
    }

    #[test]
    fn a_period_never_ends_before_it_starts() {
        let start: YearMonth = "2025-03".parse().expect("a month");
        let before: YearMonth = "2024-12".parse().expect("a month");

        assert!(Period::new(start, Some(before)).is_err());
        assert!(Period::new(start, Some(start)).is_ok());
        assert!(Period::new(start, None).is_ok());
    }
}
