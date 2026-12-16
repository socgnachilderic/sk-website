//! Identity bounded context — infrastructure layer.
//!
//! Adapters implementing the ports with concrete technologies: PostgreSQL for
//! storage, `webauthn-rs` for passkeys.

pub mod postgres;
pub mod webauthn;
