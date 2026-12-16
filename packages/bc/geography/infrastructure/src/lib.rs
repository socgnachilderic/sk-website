//! Geography bounded context — infrastructure layer.
//!
//! The country catalogue (the `keshvar` crate), the reader of GeoNames files
//! and the PostgreSQL city repository.

mod catalog;
pub mod geonames;
pub mod postgres;

pub use catalog::KeshvarCountries;
