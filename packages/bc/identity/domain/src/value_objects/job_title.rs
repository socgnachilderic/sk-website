use std::fmt;

use crate::ValidationError;
use crate::error::non_empty;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct JobTitle(String);

impl JobTitle {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when `value` is blank.
    pub fn new(value: &str) -> Result<Self, ValidationError> {
        non_empty("job title", value).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for JobTitle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_the_title() {
        assert_eq!(
            JobTitle::new("  Developer ").map(|t| t.to_string()),
            Ok("Developer".into())
        );
    }

    #[test]
    fn rejects_a_blank_title() {
        assert_eq!(
            JobTitle::new("   "),
            Err(ValidationError::Empty { field: "job title" })
        );
    }
}
