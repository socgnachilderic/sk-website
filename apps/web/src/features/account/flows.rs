//! What a button of the account pages does: a server function, the browser's
//! passkey, then the server again.

use super::AccessFailure;
use super::api::{finish_enrolment, finish_sign_in, start_enrolment, start_sign_in};
use super::passkey;

/// Signs in with one of the passkeys of the account named by `identifier`.
pub(crate) async fn sign_in_with_passkey(identifier: String) -> Result<(), AccessFailure> {
    let challenge = start_sign_in(identifier.clone())
        .await
        .map_err(|_| AccessFailure::Unexpected)??;
    let answer = passkey::sign(&challenge.options).await?;
    finish_sign_in(identifier, challenge.ceremony, answer)
        .await
        .map_err(|_| AccessFailure::Unexpected)?
}

/// Registers a passkey named `name`; returns the recovery codes when new ones
/// were printed.
pub(crate) async fn register_passkey(name: String) -> Result<Option<Vec<String>>, AccessFailure> {
    let challenge = start_enrolment()
        .await
        .map_err(|_| AccessFailure::Unexpected)??;
    let answer = passkey::create(&challenge.options).await?;
    finish_enrolment(challenge.ceremony, answer, name)
        .await
        .map_err(|_| AccessFailure::Unexpected)?
}
