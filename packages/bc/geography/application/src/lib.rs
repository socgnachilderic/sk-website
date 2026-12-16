//! Geography bounded context — application layer.
//!
//! Use cases over the [`CountryCatalog`] and [`CityRepository`] ports: the
//! searches behind the place fields of a profile, and the import of the
//! gazetteer. They return plain DTOs.
//!
//! [`CountryCatalog`]: geography_domain::CountryCatalog
//! [`CityRepository`]: geography_domain::CityRepository

pub mod commands;
mod dto;
mod error;
pub mod queries;
#[cfg(test)]
mod testing;

pub use dto::{CityDto, CountryDto, PlaceDto};
pub use error::GeographyError;
