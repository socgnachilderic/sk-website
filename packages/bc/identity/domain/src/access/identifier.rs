use std::fmt;
use std::str::FromStr;

use crate::ValidationError;
use crate::value_objects::{Email, PhoneNumber};

/// What a person types to name their account when signing in: their email
/// address, or their phone number.
///
/// A phone number is kept as its digits alone, dial code first: `+237 690 00
/// 00 00`, `+237690000000` and `00237 690000000` name the same account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identifier {
    Email(Email),
    Phone(PhoneDigits),
}

impl FromStr for Identifier {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.contains('@') {
            Email::parse(value).map(Self::Email)
        } else {
            value.parse().map(Self::Phone)
        }
    }
}

/// The email address as given, or the phone number as `+` and its digits:
/// what an identity provider is asked about.
impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Email(email) => f.write_str(email.as_str()),
            Self::Phone(digits) => digits.fmt(f),
        }
    }
}

/// An international phone number reduced to its digits, dial code first: what
/// two spellings of the same number have in common.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PhoneDigits(String);

impl PhoneDigits {
    /// E.164 caps a number at 15 digits; fewer than 8 cannot be one.
    const LENGTH: std::ops::RangeInclusive<usize> = 8..=15;

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&PhoneNumber> for PhoneDigits {
    fn from(number: &PhoneNumber) -> Self {
        Self(format!("{}{}", number.dial_code(), number.number()))
    }
}

impl FromStr for PhoneDigits {
    type Err = ValidationError;

    /// Accepts the number with its dial code, after `+` or `00`, with spaces,
    /// dots, dashes or brackets between groups.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = || ValidationError::InvalidPhoneNumber {
            value: value.to_owned(),
        };
        let trimmed = value.trim();
        let international = trimmed
            .strip_prefix('+')
            .or_else(|| trimmed.strip_prefix("00"))
            .ok_or_else(invalid)?;
        let mut digits = String::new();

        for c in international.chars() {
            match c {
                '0'..='9' => digits.push(c),
                ' ' | '.' | '-' | '(' | ')' => {}
                _ => return Err(invalid()),
            }
        }

        if !Self::LENGTH.contains(&digits.len()) {
            return Err(invalid());
        }

        Ok(Self(digits))
    }
}

impl fmt::Display for PhoneDigits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "+{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_at_sign_makes_an_email() {
        assert_eq!(
            "Ada@Example.com".parse(),
            Ok(Identifier::Email(
                Email::parse("Ada@Example.com").expect("valid")
            ))
        );
        assert!("ada@".parse::<Identifier>().is_err());
    }

    #[test]
    fn every_spelling_of_a_number_gives_the_same_digits() {
        let stored: PhoneNumber = "+237 690000000".parse().expect("valid");

        for typed in [
            "+237 690000000",
            "+237690000000",
            "00237 690 00 00 00",
            "+237 (690) 00-00.00",
        ] {
            assert_eq!(
                typed.parse::<Identifier>(),
                Ok(Identifier::Phone(PhoneDigits::from(&stored))),
                "{typed}"
            );
        }
    }

    #[test]
    fn a_number_needs_its_dial_code_and_digits_only() {
        for typed in ["690000000", "+237 69x000000", "+123", "+1234567890123456"] {
            assert!(typed.parse::<Identifier>().is_err(), "{typed}");
        }
    }
}
