//! What the pickers of the sheet list: countries, dial codes, cities.

use crate::features::geography::{CityView, CountryView};
use crate::shared::components::Choice;

/// A dial code as the phone's picker shows it.
pub(super) fn dial_choice(code: &str, dial_code: u16, flag: &str, name: Option<String>) -> Choice {
    Choice {
        key: code.to_owned(),
        label: format!("+{dial_code}"),
        detail: name,
        lead: Some(flag.to_owned()),
    }
}

impl From<CountryView> for Choice {
    fn from(country: CountryView) -> Self {
        Self {
            key: country.code,
            label: country.name,
            detail: Some(format!("+{}", country.dial_code)),
            lead: Some(country.flag),
        }
    }
}

impl From<CityView> for Choice {
    fn from(city: CityView) -> Self {
        Self {
            key: city.id.to_string(),
            label: city.name,
            detail: city.region,
            lead: None,
        }
    }
}
