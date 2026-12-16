use std::future::Future;

use chrono::{DateTime, Utc};
use sk_kernel::RepositoryError;

use super::{LoginLink, Passkey, PasskeyId, SecretHash, Session, StoredCredential};
use crate::value_objects::AccountId;

/// Persistence port for what gives access to an account: passkeys, recovery
/// codes, sign-in links and sessions.
pub trait AccessRepository: Send + Sync {
    fn insert_passkey(
        &self,
        passkey: &Passkey,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn passkeys_of(
        &self,
        account: AccountId,
    ) -> impl Future<Output = Result<Vec<Passkey>, RepositoryError>> + Send;

    /// Records a sign-in with a passkey, and its new counters when they moved.
    fn passkey_used(
        &self,
        passkey: PasskeyId,
        credential: Option<&StoredCredential>,
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Replaces every recovery code of `account`.
    fn replace_recovery_codes(
        &self,
        account: AccountId,
        hashes: &[SecretHash],
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Marks an unused code as used, at once: two requests with the same code
    /// cannot both succeed. Returns the account it belongs to.
    fn use_recovery_code(
        &self,
        hash: SecretHash,
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<Option<AccountId>, RepositoryError>> + Send;

    fn unused_recovery_codes(
        &self,
        account: AccountId,
    ) -> impl Future<Output = Result<usize, RepositoryError>> + Send;

    fn insert_login_link(
        &self,
        link: &LoginLink,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find_login_link(
        &self,
        hash: SecretHash,
    ) -> impl Future<Output = Result<Option<LoginLink>, RepositoryError>> + Send;

    /// Marks an unused link as used, at once. Returns whether it was unused.
    fn use_login_link(
        &self,
        hash: SecretHash,
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn insert_session(
        &self,
        session: &Session,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find_session(
        &self,
        hash: SecretHash,
    ) -> impl Future<Output = Result<Option<Session>, RepositoryError>> + Send;

    fn delete_session(
        &self,
        hash: SecretHash,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
