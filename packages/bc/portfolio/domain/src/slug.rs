use std::fmt;
use std::str::FromStr;

use crate::ValidationError;

/// Names a case study or a technology in addresses, content files and across
/// imports: `sk-website`, `rust`, `postgresql`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slug(String);

impl Slug {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Slug {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let valid = !value.is_empty()
            && value.len() <= 80
            && !value.starts_with('-')
            && !value.ends_with('-')
            && !value.contains("--")
            && value
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if valid {
            Ok(Self(value.to_owned()))
        } else {
            Err(ValidationError::InvalidSlug {
                value: value.to_owned(),
            })
        }
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_lowercase_words_joined_by_hyphens() {
        for value in ["rust", "sk-website", "c3", "event-storming-2"] {
            assert_eq!(value.parse::<Slug>().expect(value).as_str(), value);
        }
    }

    #[test]
    fn rejects_anything_else() {
        for value in ["", "Rust", "-rust", "rust-", "a--b", "c++", "é", "a b"] {
            assert!(value.parse::<Slug>().is_err(), "{value}");
        }
    }
}
