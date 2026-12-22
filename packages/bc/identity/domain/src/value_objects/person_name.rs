use crate::ValidationError;
use crate::error::non_empty;

/// First and last name, kept as written apart from surrounding spaces.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PersonName {
    first_name: String,
    last_name: String,
}

impl PersonName {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the first or the last name is blank.
    pub fn new(first_name: &str, last_name: &str) -> Result<Self, ValidationError> {
        Ok(Self {
            first_name: non_empty("first name", first_name)?,
            last_name: non_empty("last name", last_name)?,
        })
    }

    pub fn first_name(&self) -> &str {
        &self.first_name
    }

    pub fn last_name(&self) -> &str {
        &self.last_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_case_as_written() {
        let name = PersonName::new(" Ada ", "McLovelace").expect("valid name");

        assert_eq!(name.first_name(), "Ada");
        assert_eq!(name.last_name(), "McLovelace");
    }

    #[test]
    fn requires_both_names() {
        assert_eq!(
            PersonName::new("", "Lovelace"),
            Err(ValidationError::Empty {
                field: "first name"
            })
        );
        assert_eq!(
            PersonName::new("Ada", " "),
            Err(ValidationError::Empty { field: "last name" })
        );
    }
}
