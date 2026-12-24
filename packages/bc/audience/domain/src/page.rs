use std::fmt;
use std::str::FromStr;

use crate::ValidationError;

/// The longest path counted: anything longer is not a page of the site.
const LONGEST: usize = 160;

/// A page of the public site, named by its path without the language:
/// `/`, `/projects`, `/projects/sk-website`. Both languages of a page add
/// to the same totals.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PagePath(String);

impl PagePath {
    /// # Errors
    ///
    /// [`ValidationError::PagePath`] unless `value` is `/` followed by
    /// lowercase segments of letters, digits and dashes.
    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        let valid = value.len() <= LONGEST
            && value.starts_with('/')
            && (value == "/"
                || value[1..].split('/').all(|segment| {
                    !segment.is_empty()
                        && segment.bytes().all(|byte| {
                            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'
                        })
                }));

        if valid {
            Ok(Self(value.to_owned()))
        } else {
            Err(ValidationError::PagePath(value.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PagePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for PagePath {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_a_clean_path() {
        for path in [
            "/",
            "/projects",
            "/projects/sk-website",
            "/technologies/rust-2024",
        ] {
            assert_eq!(
                PagePath::parse(path).map(|page| page.to_string()),
                Ok(path.to_owned())
            );
        }

        for path in [
            "",
            "projects",
            "/Projects",
            "/projects/",
            "//",
            "/a?b=1",
            "/fr/../admin",
        ] {
            assert!(PagePath::parse(path).is_err(), "{path} is refused");
        }

        assert!(PagePath::parse(&format!("/{}", "a".repeat(LONGEST))).is_err());
    }
}
