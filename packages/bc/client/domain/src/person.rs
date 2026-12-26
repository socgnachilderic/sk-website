use crate::ValidationError;
use crate::error::line;

/// The longest name kept, and the longest address email allows.
const LONGEST_NAME: usize = 80;
const LONGEST_EMAIL: usize = 254;

/// Someone the owner deals with: a name, and an address to write to. Every
/// part holds on one line, so none can add a header to an email.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    first_name: String,
    last_name: String,
    email: String,
}

impl Person {
    /// # Errors
    ///
    /// [`ValidationError`] when a name is blank or too long, or when the
    /// address cannot be one.
    pub fn new(first_name: &str, last_name: &str, email: &str) -> Result<Self, ValidationError> {
        Ok(Self {
            first_name: line("first name", first_name, LONGEST_NAME)?,
            last_name: line("last name", last_name, LONGEST_NAME)?,
            email: address(email)?,
        })
    }

    pub fn first_name(&self) -> &str {
        &self.first_name
    }

    pub fn last_name(&self) -> &str {
        &self.last_name
    }

    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn email(&self) -> &str {
        &self.email
    }
}

/// An address someone may own. Whether they do is only known once they
/// answer: this catches what was mistyped.
fn address(value: &str) -> Result<String, ValidationError> {
    let value = value.trim();
    let written = value.len() <= LONGEST_EMAIL
        && !value
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | ',' | ';'));
    let shaped = value.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty()
            && !domain.contains('@')
            && domain.contains('.')
            && domain.split('.').all(|label| !label.is_empty())
    });

    if written && shaped {
        Ok(value.to_lowercase())
    } else {
        Err(ValidationError::InvalidEmail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_is_kept_without_stray_blanks() {
        let grace =
            Person::new("  Grace ", "Murray\nHopper", " Grace@Example.com ").expect("a person");

        assert_eq!(grace.full_name(), "Grace Murray Hopper");
        assert_eq!(grace.email(), "grace@example.com");
    }

    #[test]
    fn an_address_that_cannot_be_one_is_refused() {
        for email in [
            "",
            "grace",
            "@example.com",
            "grace@",
            "grace@example",
            "grace@example..com",
            "a@b@c.com",
            "grace@example.com\nBcc: all@example.com",
            "Grace <grace@example.com>",
        ] {
            assert_eq!(
                Person::new("Grace", "Hopper", email),
                Err(ValidationError::InvalidEmail),
                "{email}"
            );
        }
    }

    #[test]
    fn a_name_is_needed() {
        assert_eq!(
            Person::new(" ", "Hopper", "grace@example.com"),
            Err(ValidationError::Empty {
                field: "first name"
            })
        );
    }
}
