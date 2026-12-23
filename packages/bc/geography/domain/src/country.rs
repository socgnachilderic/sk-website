use std::fmt;
use std::str::FromStr;

use crate::ValidationError;

/// An ISO 3166-1 alpha-2 country code, in capitals: `CM`, `FR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CountryCode([u8; 2]);

impl CountryCode {
    pub fn as_str(&self) -> &str {
        // Two ASCII capitals, checked when parsed.
        std::str::from_utf8(&self.0).unwrap_or("??")
    }
}

impl FromStr for CountryCode {
    type Err = ValidationError;

    /// Accepts two ASCII letters, in either case.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().as_bytes() {
            [a, b] if a.is_ascii_alphabetic() && b.is_ascii_alphabetic() => {
                Ok(Self([a.to_ascii_uppercase(), b.to_ascii_uppercase()]))
            }
            _ => Err(ValidationError::InvalidCountryCode {
                value: value.to_owned(),
            }),
        }
    }
}

impl fmt::Display for CountryCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A country as a profile shows it, named in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Country {
    pub code: CountryCode,
    pub name: String,
    /// The international dialling code, `237` for Cameroon.
    pub dial_code: u16,
    /// Its flag, as an emoji.
    pub flag: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_two_letters_in_capitals() {
        let code: CountryCode = "cm".parse().expect("a valid code");
        assert_eq!(code.as_str(), "CM");

        for value in ["", "C", "CMR", "1M", "é"] {
            assert!(value.parse::<CountryCode>().is_err(), "{value}");
        }
    }
}
