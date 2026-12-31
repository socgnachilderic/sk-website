use std::fmt;

use crate::ValidationError;
use crate::error::short;

/// The name someone chooses to appear under, instead of their own.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DisplayName(String);

impl DisplayName {
    pub const LONGEST: usize = 40;

    /// # Errors
    ///
    /// [`ValidationError::Empty`] when `value` is blank,
    /// [`ValidationError::TooLong`] past [`Self::LONGEST`] characters.
    pub fn new(value: &str) -> Result<Self, ValidationError> {
        // On a single line, its spaces folded.
        let folded = value.split_whitespace().collect::<Vec<_>>().join(" ");
        short("display name", &folded, Self::LONGEST).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DisplayName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_on_a_line_of_forty_characters() {
        assert_eq!(
            DisplayName::new("  Ada \n L. ").map(|name| name.to_string()),
            Ok("Ada L.".to_owned())
        );
        assert!(DisplayName::new(" ").is_err());
        assert!(DisplayName::new(&"é".repeat(DisplayName::LONGEST)).is_ok());
        assert!(DisplayName::new(&"é".repeat(DisplayName::LONGEST + 1)).is_err());
    }
}
