use std::future::Future;

use chrono::{DateTime, Utc};
use sk_kernel::RepositoryError;

use uuid::Uuid;

use super::{
    LoginLink, OneTimeCode, Passkey, PasskeyId, PasswordDigest, ProviderLink, SecretHash, Session,
    StoredCredential,
};
use crate::value_objects::AccountId;

/// Persistence port for what gives access to an account: links to an identity
/// provider, passwords, one-time codes, passkeys, recovery codes, sign-in
/// links and sessions.
pub trait AccessRepository: Send + Sync {
    /// The account's link to `provider`, if it was ever signed in through it.
    fn provider_link(
        &self,
        account: AccountId,
        provider: &str,
    ) -> impl Future<Output = Result<Option<ProviderLink>, RepositoryError>> + Send;

    /// The account linked to the provider's `subject`, if any.
    fn account_linked_to(
        &self,
        provider: &str,
        subject: &str,
    ) -> impl Future<Output = Result<Option<AccountId>, RepositoryError>> + Send;

    /// Stores a link, replacing the account's previous one to the same
    /// provider.
    fn save_provider_link(
        &self,
        link: &ProviderLink,
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn password_of(
        &self,
        account: AccountId,
    ) -> impl Future<Output = Result<Option<PasswordDigest>, RepositoryError>> + Send;

    /// Sets the account's password, replacing the previous one.
    fn set_password(
        &self,
        account: AccountId,
        digest: &PasswordDigest,
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Stores a new one-time code; the account's previous ones stop working.
    fn replace_one_time_code(
        &self,
        code: &OneTimeCode,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// The account's latest one-time code, if any.
    fn latest_one_time_code(
        &self,
        account: AccountId,
    ) -> impl Future<Output = Result<Option<OneTimeCode>, RepositoryError>> + Send;

    /// Counts a wrong attempt on a one-time code.
    fn count_code_attempt(
        &self,
        code: Uuid,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Marks an unused one-time code as used, at once: two requests with the
    /// same code cannot both succeed. Returns whether it was unused.
    fn use_one_time_code(
        &self,
        code: Uuid,
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn insert_passkey(
        &self,
        passkey: &Passkey,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Removes a passkey of `account`; answers whether it had it.
    fn remove_passkey(
        &self,
        account: AccountId,
        passkey: PasskeyId,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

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

    /// How many links for `purpose` the account was sent since `since`.
    fn count_login_links(
        &self,
        account: AccountId,
        purpose: super::LinkPurpose,
        since: DateTime<Utc>,
    ) -> impl Future<Output = Result<usize, RepositoryError>> + Send;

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
