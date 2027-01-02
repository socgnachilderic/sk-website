use std::sync::Arc;

use identity_domain::access::{AccessRepository, PasskeyId};
use identity_domain::value_objects::{AccountId, DisplayName, Email, PersonName};
use identity_domain::{Account, AccountRepository};
use sk_kernel::{Actor, CommandHandler, Language, Person, PersonalRecords, QueryHandler, Records};
use uuid::Uuid;

use crate::IdentityError;

/// What anyone does with their own account, over the accounts, what gives
/// access to them, and all that the site keeps about a person.
#[derive(Debug)]
pub struct AccountHandler<A, X, R> {
    accounts: Arc<A>,
    access: Arc<X>,
    records: Arc<R>,
}

impl<A: AccountRepository, X, R> AccountHandler<A, X, R> {
    pub fn new(accounts: Arc<A>, access: Arc<X>, records: Arc<R>) -> Self {
        Self {
            accounts,
            access,
            records,
        }
    }

    /// The account `actor` is signed in to.
    async fn own(&self, actor: &Actor) -> Result<Account, IdentityError> {
        self.accounts
            .find(AccountId::from_uuid(actor.signed_in()?))
            .await?
            .ok_or(IdentityError::NoSession)
    }
}

fn person(account: &Account) -> Person {
    let profile = account.profile();
    Person {
        account: *account.id().as_uuid(),
        first_name: profile.name.first_name().to_owned(),
        last_name: profile.name.last_name().to_owned(),
        shown_name: account.shown_name(),
        email: profile.email.to_string(),
    }
}

/// How someone is known on the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileDto {
    pub first_name: String,
    pub last_name: String,
    /// The name chosen to appear under, if any.
    pub display_name: Option<String>,
    pub email: String,
    pub language: Language,
}

#[derive(Debug, Clone)]
pub struct GetMyProfile {
    pub actor: Actor,
}

impl<A, X, R> QueryHandler<GetMyProfile> for AccountHandler<A, X, R>
where
    A: AccountRepository,
    X: AccessRepository,
    R: PersonalRecords,
{
    type Output = ProfileDto;
    type Error = IdentityError;

    async fn handle(&self, query: GetMyProfile) -> Result<ProfileDto, IdentityError> {
        let account = self.own(&query.actor).await?;
        let Person {
            first_name,
            last_name,
            email,
            ..
        } = person(&account);
        Ok(ProfileDto {
            first_name,
            last_name,
            display_name: account.display_name().map(ToString::to_string),
            email,
            language: account.language(),
        })
    }
}

/// Someone corrects their name, chooses the one they appear under (blank:
/// their own) and the language the site writes to them in.
#[derive(Debug, Clone)]
pub struct UpdateProfile {
    pub actor: Actor,
    pub first_name: String,
    pub last_name: String,
    pub display_name: String,
    pub language: Language,
}

impl<A, X, R> CommandHandler<UpdateProfile> for AccountHandler<A, X, R>
where
    A: AccountRepository,
    X: AccessRepository,
    R: PersonalRecords,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: UpdateProfile) -> Result<(), IdentityError> {
        let mut account = self.own(&command.actor).await?;
        let name = PersonName::new(&command.first_name, &command.last_name)?;

        let display_name = match command.display_name.trim() {
            "" => None,
            chosen => Some(DisplayName::new(chosen)?),
        };

        account.describe(name, display_name, command.language);
        self.accounts.update(&account).await?;
        Ok(self.records.rename(&person(&account)).await?)
    }
}

/// Someone gives up a passkey: a lost device no longer signs in.
#[derive(Debug, Clone)]
pub struct RemovePasskey {
    pub actor: Actor,
    pub passkey: Uuid,
}

impl<A, X, R> CommandHandler<RemovePasskey> for AccountHandler<A, X, R>
where
    A: AccountRepository,
    X: AccessRepository,
    R: PersonalRecords,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: RemovePasskey) -> Result<(), IdentityError> {
        let account = AccountId::from_uuid(command.actor.signed_in()?);
        let passkey = PasskeyId::from_uuid(command.passkey);

        if self.access.remove_passkey(account, passkey).await? {
            Ok(())
        } else {
            Err(IdentityError::NoPasskey)
        }
    }
}

/// Everything the site keeps about whoever asks.
#[derive(Debug, Clone)]
pub struct GatherMyData {
    pub actor: Actor,
}

impl<A, X, R> QueryHandler<GatherMyData> for AccountHandler<A, X, R>
where
    A: AccountRepository,
    X: AccessRepository,
    R: PersonalRecords,
{
    type Output = Records;
    type Error = IdentityError;

    async fn handle(&self, query: GatherMyData) -> Result<Records, IdentityError> {
        let account = self.own(&query.actor).await?;
        Ok(self.records.gather(&person(&account)).await?)
    }
}

/// Someone leaves: their account goes, and their name goes off what stays.
/// The address typed confirms it. The owner's account stays: the site has
/// no other.
#[derive(Debug, Clone)]
pub struct DeleteAccount {
    pub actor: Actor,
    pub email: String,
}

impl<A, X, R> CommandHandler<DeleteAccount> for AccountHandler<A, X, R>
where
    A: AccountRepository,
    X: AccessRepository,
    R: PersonalRecords,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: DeleteAccount) -> Result<(), IdentityError> {
        let account = self.own(&command.actor).await?;

        if account.is_owner() {
            return Err(IdentityError::NotForOwner);
        }

        if Email::parse(&command.email).ok().as_ref() != Some(&account.profile().email) {
            return Err(IdentityError::NotConfirmed);
        }

        Ok(self.records.erase(&person(&account)).await?)
    }
}
