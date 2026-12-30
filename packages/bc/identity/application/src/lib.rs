//! Identity bounded context — application layer.
//!
//! Use cases orchestrating the domain through its ports: the
//! [`AccountRepository`], the [`AccessRepository`], the [`PasskeyCeremony`]
//! and the [`IdentityProvider`], which checks passwords and codes first when
//! there is one and leaves them to the site while it is away. Commands change state, queries only read it; both
//! return plain DTOs so the presentation layer never handles domain objects.
//!
//! [`AccountRepository`]: identity_domain::AccountRepository
//! [`AccessRepository`]: identity_domain::access::AccessRepository

pub mod commands;
pub mod directory;
mod dto;
mod error;
pub mod invitations;
pub mod members;
pub mod ports;
pub mod queries;
#[cfg(test)]
mod testing;

pub use dto::{AccessOverview, AccountDto, Enrolment, IssuedSecret, LinkDestination, PasskeyDto};
pub use error::IdentityError;
/// The secrets the commands take, read from cookies by the presentation layer.
pub use identity_domain::access::Secret;
pub use ports::{IdentityProvider, PasskeyCeremony};
