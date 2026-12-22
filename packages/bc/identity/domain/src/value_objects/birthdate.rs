use std::fmt;
use std::str::FromStr;

use chrono::NaiveDate;

use crate::ValidationError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Birthdate(NaiveDate);

impl Birthdate {
    pub fn new(date: NaiveDate) -> Self {
        Self(date)
    }

    pub fn date(&self) -> NaiveDate {
        self.0
    }
}

impl FromStr for Birthdate {
    type Err = ValidationError;

    /// Parses an ISO 8601 calendar date: `YYYY-MM-DD`.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
            .map(Self)
            .map_err(|_| ValidationError::InvalidDate {
                value: value.to_owned(),
            })
    }
}

impl fmt::Display for Birthdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.format("%Y-%m-%d").fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_an_iso_date() {
        let birthdate: Birthdate = "1990-01-31".parse().expect("valid date");

        assert_eq!(birthdate.to_string(), "1990-01-31");
    }

    #[test]
    fn rejects_an_impossible_date() {
        assert!("1990-02-30".parse::<Birthdate>().is_err());
        assert!("31/01/1990".parse::<Birthdate>().is_err());
    }
}
