//! The owner's account: signing in with a passkey or a recovery code,
//! registering passkeys, printing recovery codes. Backed by the identity
//! bounded context.

mod api;
mod flows;
mod model;
mod passkey;

pub(crate) use api::{fetch_account, renew_recovery_codes, sign_in_with_code, sign_out};
pub(crate) use flows::{register_passkey, sign_in_with_passkey};
pub(crate) use model::{AccessFailure, AccountView, PasskeyView};
