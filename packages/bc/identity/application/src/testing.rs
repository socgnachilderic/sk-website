//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository ports are asynchronous; the in-memory doubles have nothing to await"
)]

use std::sync::{Mutex, MutexGuard};

use chrono::{DateTime, Utc};
use identity_domain::access::{
    AccessRepository, Channel, LoginLink, OneTimeCode, Passkey, PasskeyId, PasskeyName,
    PasswordDigest, PhoneDigits, Secret, SecretHash, Session, StoredCredential,
};
use identity_domain::value_objects::{AccountId, Email, JobTitle, Location, PersonName};
use identity_domain::{Account, AccountRepository, Profile};
use sk_kernel::RepositoryError;
use uuid::Uuid;

use crate::ports::{
    CeremonyError, CeremonyId, Challenge, CodeMessage, DeliveryError, NewCredential,
    OneTimeCodeSender, PasskeyCeremony, UsedPasskey,
};

/// A poisoned lock only means another test thread panicked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Keeps accounts in memory; enough to exercise the use cases without a database.
#[derive(Debug, Default)]
pub(crate) struct InMemoryAccountRepository {
    accounts: Mutex<Vec<Account>>,
}

impl InMemoryAccountRepository {
    pub(crate) fn with(accounts: Vec<Account>) -> Self {
        Self {
            accounts: Mutex::new(accounts),
        }
    }

    pub(crate) fn len(&self) -> usize {
        lock(&self.accounts).len()
    }

    pub(crate) fn owner(&self) -> AccountId {
        lock(&self.accounts)
            .iter()
            .find(|account| account.is_owner())
            .expect("an owner is registered")
            .id()
    }
}

impl AccountRepository for InMemoryAccountRepository {
    async fn insert(&self, account: &Account) -> Result<(), RepositoryError> {
        lock(&self.accounts).push(account.clone());
        Ok(())
    }

    async fn find_owner(&self) -> Result<Option<Account>, RepositoryError> {
        Ok(lock(&self.accounts)
            .iter()
            .find(|account| account.is_owner())
            .cloned())
    }

    async fn find(&self, id: AccountId) -> Result<Option<Account>, RepositoryError> {
        Ok(lock(&self.accounts)
            .iter()
            .find(|account| account.id() == id)
            .cloned())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<Account>, RepositoryError> {
        Ok(lock(&self.accounts)
            .iter()
            .find(|account| &account.profile().email == email)
            .cloned())
    }

    async fn find_by_phone(&self, phone: &PhoneDigits) -> Result<Option<Account>, RepositoryError> {
        Ok(lock(&self.accounts)
            .iter()
            .find(|account| &PhoneDigits::from(&account.profile().phone_number) == phone)
            .cloned())
    }
}

#[derive(Debug)]
struct StoredCode {
    account: AccountId,
    hash: SecretHash,
    used: bool,
}

/// Keeps passkeys, codes, links and sessions in memory.
#[derive(Debug, Default)]
pub(crate) struct InMemoryAccessRepository {
    passwords: Mutex<Vec<(AccountId, PasswordDigest)>>,
    one_time_codes: Mutex<Vec<OneTimeCode>>,
    passkeys: Mutex<Vec<Passkey>>,
    codes: Mutex<Vec<StoredCode>>,
    links: Mutex<Vec<LoginLink>>,
    sessions: Mutex<Vec<Session>>,
}

impl InMemoryAccessRepository {
    pub(crate) fn add_passkey(&self, account: AccountId) {
        lock(&self.passkeys).push(Passkey {
            id: PasskeyId::generate(),
            account,
            credential_id: Uuid::new_v4().as_bytes().to_vec(),
            name: PasskeyName::new("Laptop").expect("valid name"),
            credential: StoredCredential("{}".to_owned()),
            created_at: Utc::now(),
            last_used_at: None,
        });
    }

    pub(crate) fn passkeys(&self, account: AccountId) -> Vec<Passkey> {
        lock(&self.passkeys)
            .iter()
            .filter(|passkey| passkey.account == account)
            .cloned()
            .collect()
    }

    pub(crate) fn has_session(&self, secret: &Secret) -> bool {
        lock(&self.sessions)
            .iter()
            .any(|session| session.hash() == secret.hash())
    }

    pub(crate) fn session_count(&self) -> usize {
        lock(&self.sessions).len()
    }

    pub(crate) fn login_link_used(&self, secret: &Secret) -> bool {
        lock(&self.links)
            .iter()
            .any(|link| link.hash() == secret.hash() && link.used_at().is_some())
    }
}

impl AccessRepository for InMemoryAccessRepository {
    async fn password_of(
        &self,
        account: AccountId,
    ) -> Result<Option<PasswordDigest>, RepositoryError> {
        Ok(lock(&self.passwords)
            .iter()
            .find(|(owner, _)| *owner == account)
            .map(|(_, digest)| digest.clone()))
    }

    async fn set_password(
        &self,
        account: AccountId,
        digest: &PasswordDigest,
        _at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        let mut passwords = lock(&self.passwords);
        passwords.retain(|(owner, _)| *owner != account);
        passwords.push((account, digest.clone()));
        Ok(())
    }

    async fn replace_one_time_code(&self, code: &OneTimeCode) -> Result<(), RepositoryError> {
        let mut codes = lock(&self.one_time_codes);
        codes.retain(|stored| stored.account() != code.account());
        codes.push(code.clone());
        Ok(())
    }

    async fn latest_one_time_code(
        &self,
        account: AccountId,
    ) -> Result<Option<OneTimeCode>, RepositoryError> {
        Ok(lock(&self.one_time_codes)
            .iter()
            .find(|code| code.account() == account)
            .cloned())
    }

    async fn count_code_attempt(&self, code: Uuid) -> Result<(), RepositoryError> {
        for stored in lock(&self.one_time_codes).iter_mut() {
            if stored.id() == code {
                *stored = rewritten(stored, stored.attempts() + 1, stored.used_at());
            }
        }
        Ok(())
    }

    async fn use_one_time_code(
        &self,
        code: Uuid,
        at: DateTime<Utc>,
    ) -> Result<bool, RepositoryError> {
        let mut codes = lock(&self.one_time_codes);
        let Some(stored) = codes
            .iter_mut()
            .find(|stored| stored.id() == code && stored.used_at().is_none())
        else {
            return Ok(false);
        };
        *stored = rewritten(stored, stored.attempts(), Some(at));
        Ok(true)
    }

    async fn insert_passkey(&self, passkey: &Passkey) -> Result<(), RepositoryError> {
        lock(&self.passkeys).push(passkey.clone());
        Ok(())
    }

    async fn passkeys_of(&self, account: AccountId) -> Result<Vec<Passkey>, RepositoryError> {
        Ok(self.passkeys(account))
    }

    async fn passkey_used(
        &self,
        passkey: PasskeyId,
        credential: Option<&StoredCredential>,
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        if let Some(stored) = lock(&self.passkeys)
            .iter_mut()
            .find(|stored| stored.id == passkey)
        {
            stored.last_used_at = Some(at);
            if let Some(credential) = credential {
                stored.credential = credential.clone();
            }
        }
        Ok(())
    }

    async fn replace_recovery_codes(
        &self,
        account: AccountId,
        hashes: &[SecretHash],
        _at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        let mut codes = lock(&self.codes);
        codes.retain(|code| code.account != account);
        codes.extend(hashes.iter().map(|hash| StoredCode {
            account,
            hash: *hash,
            used: false,
        }));
        Ok(())
    }

    async fn use_recovery_code(
        &self,
        hash: SecretHash,
        _at: DateTime<Utc>,
    ) -> Result<Option<AccountId>, RepositoryError> {
        Ok(lock(&self.codes)
            .iter_mut()
            .find(|code| code.hash == hash && !code.used)
            .map(|code| {
                code.used = true;
                code.account
            }))
    }

    async fn unused_recovery_codes(&self, account: AccountId) -> Result<usize, RepositoryError> {
        Ok(lock(&self.codes)
            .iter()
            .filter(|code| code.account == account && !code.used)
            .count())
    }

    async fn insert_login_link(&self, link: &LoginLink) -> Result<(), RepositoryError> {
        lock(&self.links).push(link.clone());
        Ok(())
    }

    async fn find_login_link(
        &self,
        hash: SecretHash,
    ) -> Result<Option<LoginLink>, RepositoryError> {
        Ok(lock(&self.links)
            .iter()
            .find(|link| link.hash() == hash)
            .cloned())
    }

    async fn use_login_link(
        &self,
        hash: SecretHash,
        at: DateTime<Utc>,
    ) -> Result<bool, RepositoryError> {
        let mut links = lock(&self.links);
        let Some(link) = links
            .iter_mut()
            .find(|link| link.hash() == hash && link.used_at().is_none())
        else {
            return Ok(false);
        };
        *link = LoginLink::restore(
            link.hash(),
            link.account(),
            link.purpose(),
            link.expires_at(),
            Some(at),
        );
        Ok(true)
    }

    async fn insert_session(&self, session: &Session) -> Result<(), RepositoryError> {
        lock(&self.sessions).push(session.clone());
        Ok(())
    }

    async fn find_session(&self, hash: SecretHash) -> Result<Option<Session>, RepositoryError> {
        Ok(lock(&self.sessions)
            .iter()
            .find(|session| session.hash() == hash)
            .cloned())
    }

    async fn delete_session(&self, hash: SecretHash) -> Result<(), RepositoryError> {
        lock(&self.sessions).retain(|session| session.hash() != hash);
        Ok(())
    }
}

/// The code with other attempts and use, as storage would hand it back.
fn rewritten(code: &OneTimeCode, attempts: u8, used_at: Option<DateTime<Utc>>) -> OneTimeCode {
    OneTimeCode::restore(
        code.id(),
        code.account(),
        code.channel(),
        code.hash(),
        code.created_at(),
        attempts,
        used_at,
    )
}

/// Records the codes it is asked to send; sends by email only, as when no
/// text message service is configured.
#[derive(Debug, Default)]
pub(crate) struct RecordingSender {
    sent: Mutex<Vec<CodeMessage>>,
}

impl RecordingSender {
    pub(crate) fn sent(&self) -> Vec<CodeMessage> {
        lock(&self.sent).clone()
    }

    pub(crate) fn last_code(&self) -> String {
        lock(&self.sent)
            .last()
            .expect("a code was sent")
            .code
            .clone()
    }
}

impl OneTimeCodeSender for RecordingSender {
    fn sends(&self, channel: Channel) -> bool {
        channel == Channel::Email
    }

    async fn send(&self, message: &CodeMessage) -> Result<(), DeliveryError> {
        lock(&self.sent).push(message.clone());
        Ok(())
    }
}

/// Stands in for the browser and the WebAuthn library: an answer verifies
/// when it is [`FakeCeremony::VALID`].
#[derive(Debug, Default)]
pub(crate) struct FakeCeremony;

impl FakeCeremony {
    pub(crate) const VALID: &str = "signed";

    fn challenge() -> Challenge {
        Challenge {
            ceremony: CeremonyId(Uuid::new_v4()),
            options: "{}".to_owned(),
        }
    }

    fn verify(response: &str) -> Result<(), CeremonyError> {
        if response == Self::VALID {
            Ok(())
        } else {
            Err(CeremonyError::Rejected("bad signature".to_owned()))
        }
    }
}

impl PasskeyCeremony for FakeCeremony {
    fn start_registration(
        &self,
        _account: &Account,
        _existing: &[Passkey],
    ) -> Result<Challenge, CeremonyError> {
        Ok(Self::challenge())
    }

    fn finish_registration(
        &self,
        _ceremony: CeremonyId,
        _account: AccountId,
        response: &str,
    ) -> Result<NewCredential, CeremonyError> {
        Self::verify(response)?;
        Ok(NewCredential {
            credential_id: Uuid::new_v4().as_bytes().to_vec(),
            credential: StoredCredential("{}".to_owned()),
        })
    }

    fn start_authentication(&self, _passkeys: &[Passkey]) -> Result<Challenge, CeremonyError> {
        Ok(Self::challenge())
    }

    fn finish_authentication(
        &self,
        _ceremony: CeremonyId,
        response: &str,
        passkeys: &[Passkey],
    ) -> Result<UsedPasskey, CeremonyError> {
        Self::verify(response)?;
        let passkey = passkeys.first().ok_or(CeremonyError::Unknown)?;
        Ok(UsedPasskey {
            passkey: passkey.id,
            updated: None,
        })
    }
}

/// A valid profile whose only distinguishing field is the email address.
pub(crate) fn profile(email: &str) -> Profile {
    Profile {
        name: PersonName::new("Ada", "Lovelace").expect("valid name"),
        job_title: JobTitle::new("Developer").expect("valid job title"),
        birthdate: "1815-12-10".parse().expect("valid birthdate"),
        email: Email::parse(email).expect("valid email"),
        phone_number: "+44 2079460000".parse().expect("valid phone number"),
        location: Location::new("United Kingdom", "London").expect("valid location"),
    }
}
