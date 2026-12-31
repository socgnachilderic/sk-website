use std::future::Future;

use sk_kernel::RepositoryError;

use uuid::Uuid;

use crate::Account;
use crate::access::PhoneDigits;
use crate::invitation::{Invitation, InvitationId};
use crate::value_objects::{AccountId, Email};

/// Persistence port for [`Account`]s, implemented by the infrastructure layer.
pub trait AccountRepository: Send + Sync {
    /// Inserts a new account.
    fn insert(&self, account: &Account)
    -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Keeps the name, the display name and the language of an account.
    fn update(&self, account: &Account)
    -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Gives an account one more grant; one it holds already changes
    /// nothing.
    fn add_grant(
        &self,
        account: AccountId,
        grant: sk_kernel::Grant,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Returns the owner of the website, if registered.
    fn find_owner(&self) -> impl Future<Output = Result<Option<Account>, RepositoryError>> + Send;

    fn find(
        &self,
        id: AccountId,
    ) -> impl Future<Output = Result<Option<Account>, RepositoryError>> + Send;

    fn find_by_email(
        &self,
        email: &Email,
    ) -> impl Future<Output = Result<Option<Account>, RepositoryError>> + Send;

    /// The account whose phone number has these digits, however it was
    /// written.
    fn find_by_phone(
        &self,
        phone: &PhoneDigits,
    ) -> impl Future<Output = Result<Option<Account>, RepositoryError>> + Send;
}

/// Persistence port for the owner's [`Invitation`]s.
pub trait InvitationRepository: Send + Sync {
    /// Creates or replaces an invitation.
    fn save(
        &self,
        invitation: &Invitation,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: InvitationId,
    ) -> impl Future<Output = Result<Option<Invitation>, RepositoryError>> + Send;

    /// The invitations of an account to a resource, the latest first.
    fn of_account_to(
        &self,
        account: AccountId,
        resource: Uuid,
    ) -> impl Future<Output = Result<Vec<Invitation>, RepositoryError>> + Send;

    /// Every invitation of an account, the latest first.
    fn of_account(
        &self,
        account: AccountId,
    ) -> impl Future<Output = Result<Vec<Invitation>, RepositoryError>> + Send;

    /// Every invitation, the latest first.
    fn all(&self) -> impl Future<Output = Result<Vec<Invitation>, RepositoryError>> + Send;
}
