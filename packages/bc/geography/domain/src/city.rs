use crate::{CountryCode, ValidationError, search_key};

/// A city's identifier in the gazetteer it comes from (its GeoNames id).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CityId(pub u32);

/// A city people may live in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct City {
    id: CityId,
    country: CountryCode,
    name: String,
    /// The first-level division it lies in, to tell homonyms apart.
    region: Option<String>,
    population: u32,
}

impl City {
    /// # Errors
    ///
    /// [`ValidationError::UnnamedCity`] when the name is blank.
    pub fn new(
        id: CityId,
        country: CountryCode,
        name: &str,
        region: Option<&str>,
        population: u32,
    ) -> Result<Self, ValidationError> {
        let name = name.trim();

        if name.is_empty() {
            return Err(ValidationError::UnnamedCity);
        }

        Ok(Self {
            id,
            country,
            name: name.to_owned(),
            region: region
                .map(str::trim)
                .filter(|region| !region.is_empty())
                .map(str::to_owned),
            population,
        })
    }

    pub fn id(&self) -> CityId {
        self.id
    }

    pub fn country(&self) -> CountryCode {
        self.country
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    pub fn population(&self) -> u32 {
        self.population
    }

    /// What the city is searched by.
    pub fn search_key(&self) -> String {
        search_key(&self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_city_has_a_name() {
        let cameroon = "CM".parse().expect("a valid code");
        assert_eq!(
            City::new(CityId(1), cameroon, "  ", None, 0),
            Err(ValidationError::UnnamedCity)
        );
        let city = City::new(CityId(2), cameroon, " Ngaoundéré ", Some(" "), 231_357)
            .expect("a valid city");
        assert_eq!(city.name(), "Ngaoundéré");
        assert_eq!(city.region(), None);
        assert_eq!(city.search_key(), "ngaoundere");
    }
}
