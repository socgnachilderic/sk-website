//! Identity bounded context — infrastructure layer.
//!
//! Adapters implementing the ports with concrete technologies: PostgreSQL for
//! storage, `webauthn-rs` for passkeys, SMTP (`lettre`) for one-time codes.

pub mod delivery;
pub mod postgres;
pub mod webauthn;
