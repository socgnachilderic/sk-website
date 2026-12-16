//! Places, for the fields of a profile: the countries and their cities,
//! searched while they are typed.

mod api;
mod model;

pub(crate) use api::{search_cities, search_countries};
pub(crate) use model::{CityView, CountryView};
