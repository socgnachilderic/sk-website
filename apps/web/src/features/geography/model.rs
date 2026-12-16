use serde::{Deserialize, Serialize};

/// A country as a picker lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CountryView {
    /// ISO 3166-1 alpha-2, in capitals.
    pub(crate) code: String,
    pub(crate) name: String,
    pub(crate) dial_code: u16,
    pub(crate) flag: String,
}

#[cfg(feature = "ssr")]
impl From<geography_application::CountryDto> for CountryView {
    fn from(country: geography_application::CountryDto) -> Self {
        Self {
            code: country.code,
            name: country.name,
            dial_code: country.dial_code,
            flag: country.flag,
        }
    }
}

/// A city as a picker lists it, with its region to tell homonyms apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CityView {
    pub(crate) id: u32,
    pub(crate) name: String,
    pub(crate) region: Option<String>,
}

#[cfg(feature = "ssr")]
impl From<geography_application::CityDto> for CityView {
    fn from(city: geography_application::CityDto) -> Self {
        Self {
            id: city.id,
            name: city.name,
            region: city.region,
        }
    }
}
