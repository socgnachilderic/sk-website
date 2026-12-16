use geography_domain::{City, Country};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountryDto {
    /// ISO 3166-1 alpha-2, in capitals.
    pub code: String,
    pub name: String,
    pub dial_code: u16,
    pub flag: String,
}

impl From<Country> for CountryDto {
    fn from(country: Country) -> Self {
        Self {
            code: country.code.to_string(),
            name: country.name,
            dial_code: country.dial_code,
            flag: country.flag,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CityDto {
    pub id: u32,
    pub name: String,
    pub region: Option<String>,
}

impl From<City> for CityDto {
    fn from(city: City) -> Self {
        Self {
            id: city.id().0,
            name: city.name().to_owned(),
            region: city.region().map(str::to_owned),
        }
    }
}

/// A city and its country, both named.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceDto {
    pub country: CountryDto,
    pub city: CityDto,
}
