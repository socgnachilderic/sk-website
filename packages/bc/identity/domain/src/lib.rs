//! Identity bounded context — domain layer.
//!
//! Pure business rules: no I/O, no framework, no database; the clock is passed
//! in, and only the secrets draw from the operating system's random source.
//! Every value object is validated when it is built, so an [`Account`] can
//! never hold invalid data.

pub mod access;
mod account;
mod error;
mod repository;
pub mod value_objects;

pub use account::{Account, Profile};
pub use error::ValidationError;
pub use repository::AccountRepository;
