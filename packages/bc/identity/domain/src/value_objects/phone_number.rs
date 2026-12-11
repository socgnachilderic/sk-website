use std::fmt;
use std::str::FromStr;

use crate::ValidationError;

/// An international phone number, written `+<dial code> <number>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PhoneNumber {
    dial_code: u16,
    number: String,
}

impl PhoneNumber {
    pub fn dial_code(&self) -> u16 {
        self.dial_code
    }

    /// The subscriber number, digits only.
    pub fn number(&self) -> &str {
        &self.number
    }
}

impl FromStr for PhoneNumber {
    type Err = ValidationError;

    /// Accepts `+237 690000000`, `237 690 00 00 00` and similar: the first
    /// group is the dial code, the remaining groups form the number.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = || ValidationError::InvalidPhoneNumber {
            value: value.to_owned(),
        };

        let mut groups = value.split_whitespace();
        let dial_code = groups
            .next()
            .map(|code| code.strip_prefix('+').unwrap_or(code))
            .filter(|code| !code.is_empty() && code.chars().all(|c| c.is_ascii_digit()))
            .and_then(|code| code.parse::<u16>().ok())
            .ok_or_else(invalid)?;
        let number: String = groups.collect();

        if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
            return Err(invalid());
        }

        Ok(Self { dial_code, number })
    }
}

impl fmt::Display for PhoneNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "+{} {}", self.dial_code, self.number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dial_code_and_number() {
        let phone: PhoneNumber = "+237 690 00 00 00".parse().expect("valid phone number");

        assert_eq!(phone.dial_code(), 237);
        assert_eq!(phone.number(), "690000000");
        assert_eq!(phone.to_string(), "+237 690000000");
    }

    #[test]
    fn accepts_a_dial_code_without_plus_sign() {
        let phone: PhoneNumber = "237 690000000".parse().expect("valid phone number");

        assert_eq!(phone.to_string(), "+237 690000000");
    }

    #[test]
    fn rejects_malformed_numbers() {
        for value in ["", "+237", "690000000", "+abc 690000000", "+237 69O000000"] {
            assert!(
                value.parse::<PhoneNumber>().is_err(),
                "`{value}` should be rejected"
            );
        }
    }
}
