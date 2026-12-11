//! Identity bounded context — domain layer.
//!
//! Pure business rules: no I/O, no framework, no database. Every value object
//! is validated when it is built, so a [`User`] can never hold invalid data.

mod error;
mod repository;
mod user;
pub mod value_objects;

pub use error::ValidationError;
pub use repository::UserRepository;
pub use user::{Role, User, UserProfile};
