use crate::ValidationError;
use crate::error::non_empty;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Location {
    country: String,
    city: String,
}

impl Location {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the country or the city is blank.
    pub fn new(country: &str, city: &str) -> Result<Self, ValidationError> {
        Ok(Self {
            country: non_empty("country", country)?,
            city: non_empty("city", city)?,
        })
    }

    pub fn country(&self) -> &str {
        &self.country
    }

    pub fn city(&self) -> &str {
        &self.city
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_country_and_city() {
        assert!(Location::new("Cameroun", "Yaoundé").is_ok());
        assert_eq!(
            Location::new(" ", "Yaoundé"),
            Err(ValidationError::Empty { field: "country" })
        );
        assert_eq!(
            Location::new("Cameroun", ""),
            Err(ValidationError::Empty { field: "city" })
        );
    }
}
