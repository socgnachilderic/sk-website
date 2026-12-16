//! Geography bounded context — domain layer.
//!
//! The places people live in, as profiles name them: the countries, from a
//! catalogue, and their cities, from an imported gazetteer. Pure rules, no
//! I/O.

mod city;
mod country;
mod error;
mod ports;
mod search_key;

pub use city::{City, CityId};
pub use country::{Country, CountryCode};
pub use error::ValidationError;
pub use ports::{CityRepository, CountryCatalog};
pub use search_key::search_key;
