use std::fmt;
use std::str::FromStr;

use sk_kernel::Language;

use crate::ValidationError;
use crate::error::non_empty;

/// Where a line of the site's copy goes: `home.interface.heading`. The site
/// decides which spots exist, so the structure of its pages stays in the
/// code; only what they say is written here.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CopySpot(String);

impl CopySpot {
    /// The longest name, in bytes.
    const MAX: usize = 80;

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for CopySpot {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let named = |part: &str| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        };

        if value.len() <= Self::MAX && value.split('.').all(named) {
            Ok(Self(value.to_owned()))
        } else {
            Err(ValidationError::InvalidSpot {
                value: value.to_owned(),
            })
        }
    }
}

impl fmt::Display for CopySpot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A line of the site's copy as the owner wrote it, in one language. It
/// takes the place of the one written in the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyLine {
    spot: CopySpot,
    language: Language,
    text: String,
}

impl CopyLine {
    /// The longest line, in characters.
    pub const MAX: usize = 1000;

    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the text is blank,
    /// [`ValidationError::TooLong`] past [`CopyLine::MAX`] characters.
    pub fn new(spot: CopySpot, language: Language, text: &str) -> Result<Self, ValidationError> {
        let text = non_empty("text", text)?;

        if text.chars().count() > Self::MAX {
            return Err(ValidationError::TooLong {
                field: "text",
                most: Self::MAX,
            });
        }

        Ok(Self {
            spot,
            language,
            text,
        })
    }

    pub fn spot(&self) -> &CopySpot {
        &self.spot
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spot_is_a_dotted_name() {
        assert!("home.long_loop.heading".parse::<CopySpot>().is_ok());

        for wrong in ["", "home.", ".home", "Home.lede", "home lede", "home..lede"] {
            assert!(wrong.parse::<CopySpot>().is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_line_says_something_and_stays_a_line() {
        let line = |text: &str| {
            CopyLine::new("home.lede".parse().expect("a spot"), Language::French, text)
        };

        assert_eq!(line("  Bonjour. ").expect("a line").text(), "Bonjour.");
        assert!(matches!(line("  "), Err(ValidationError::Empty { .. })));
        assert!(matches!(
            line(&"a".repeat(CopyLine::MAX + 1)),
            Err(ValidationError::TooLong { .. })
        ));
    }
}
