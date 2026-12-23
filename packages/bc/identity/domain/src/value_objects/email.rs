use std::fmt;

use validator::ValidateEmail;

use crate::ValidationError;

/// An email address, normalised to lower case.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

impl Email {
    /// # Errors
    ///
    /// [`ValidationError::InvalidEmail`] when `value` is not an email address.
    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        let normalised = value.trim().to_lowercase();

        if !normalised.validate_email() {
            return Err(ValidationError::InvalidEmail {
                value: value.to_owned(),
            });
        }

        Ok(Self(normalised))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalises_case_and_surrounding_spaces() {
        let email = Email::parse("  Ada@Example.COM ").expect("valid email");

        assert_eq!(email.as_str(), "ada@example.com");
    }

    #[test]
    fn rejects_an_invalid_address() {
        for value in ["", "ada", "ada@", "@example.com", "ada example.com"] {
            assert!(Email::parse(value).is_err(), "`{value}` should be rejected");
        }
    }
}
