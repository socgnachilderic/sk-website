//! Identity bounded context — infrastructure layer.
//!
//! Adapters implementing the ports with concrete technologies: PostgreSQL for
//! storage, `webauthn-rs` for passkeys, SMTP (`lettre`) for one-time codes,
//! Casdoor's API (`reqwest`) as the identity provider.

pub mod delivery;
pub mod identity_provider;
pub mod postgres;
pub mod webauthn;
