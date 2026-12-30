//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository ports are asynchronous; the in-memory doubles have nothing to await"
)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use chrono::{DateTime, Utc};
use identity_domain::access::{
    AccessRepository, Channel, Failures, Identifier, LinkPurpose, LoginLink, OneTimeCode, Passkey,
    PasskeyId, PasskeyName, PasswordDigest, PhoneDigits, ProviderLink, ProviderUser, Secret,
    SecretHash, Session, SignUp, SignUpRepository, StoredCredential, ThrottleRepository,
};
use identity_domain::value_objects::{AccountId, Email, JobTitle, Location, PersonName};
use identity_domain::{Account, AccountRepository, PersonalDetails, Profile};
use sk_kernel::{Grant, Person, PersonalRecords, Records, RepositoryError};
use uuid::Uuid;

use crate::ports::{
    CeremonyError, CeremonyId, Challenge, CodeMessage, DeliveryError, IdentityProvider,
    NewCredential, NewProviderUser, OneTimeCodeSender, PasskeyCeremony, ProviderError,
    ProviderIdentity, SocialAnswer, SocialIdentity, SocialProvider, SocialProviders, UsedPasskey,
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

    async fn update(&self, account: &Account) -> Result<(), RepositoryError> {
        if let Some(stored) = lock(&self.accounts)
            .iter_mut()
            .find(|stored| stored.id() == account.id())
        {
            *stored = account.clone();
        }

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
            .find(|account| {
                account
                    .profile()
                    .phone_number
                    .as_ref()
                    .is_some_and(|number| &PhoneDigits::from(number) == phone)
            })
            .cloned())
    }

    async fn add_grant(&self, account: AccountId, grant: Grant) -> Result<(), RepositoryError> {
        if let Some(stored) = lock(&self.accounts)
            .iter_mut()
            .find(|stored| stored.id() == account)
        {
            stored.grant(grant);
        }

        Ok(())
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
    links: Mutex<Vec<ProviderLink>>,
    passwords: Mutex<Vec<(AccountId, PasswordDigest)>>,
    one_time_codes: Mutex<Vec<OneTimeCode>>,
    passkeys: Mutex<Vec<Passkey>>,
    codes: Mutex<Vec<StoredCode>>,
    login_links: Mutex<Vec<LoginLink>>,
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
        lock(&self.login_links)
            .iter()
            .any(|link| link.hash() == secret.hash() && link.used_at().is_some())
    }
}

impl AccessRepository for InMemoryAccessRepository {
    async fn provider_link(
        &self,
        account: AccountId,
        provider: &str,
    ) -> Result<Option<ProviderLink>, RepositoryError> {
        Ok(lock(&self.links)
            .iter()
            .find(|link| link.account() == account && link.provider() == provider)
            .cloned())
    }

    async fn account_linked_to(
        &self,
        provider: &str,
        subject: &str,
    ) -> Result<Option<AccountId>, RepositoryError> {
        Ok(lock(&self.links)
            .iter()
            .find(|link| link.provider() == provider && link.subject() == subject)
            .map(ProviderLink::account))
    }

    async fn save_provider_link(
        &self,
        link: &ProviderLink,
        _at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        let mut links = lock(&self.links);
        links.retain(|stored| {
            !(stored.account() == link.account() && stored.provider() == link.provider())
        });
        links.push(link.clone());
        Ok(())
    }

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

    async fn remove_passkey(
        &self,
        account: AccountId,
        passkey: PasskeyId,
    ) -> Result<bool, RepositoryError> {
        let mut passkeys = lock(&self.passkeys);
        let before = passkeys.len();
        passkeys.retain(|kept| kept.account != account || kept.id != passkey);
        Ok(passkeys.len() < before)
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
        lock(&self.login_links).push(link.clone());
        Ok(())
    }

    async fn find_login_link(
        &self,
        hash: SecretHash,
    ) -> Result<Option<LoginLink>, RepositoryError> {
        Ok(lock(&self.login_links)
            .iter()
            .find(|link| link.hash() == hash)
            .cloned())
    }

    async fn use_login_link(
        &self,
        hash: SecretHash,
        at: DateTime<Utc>,
    ) -> Result<bool, RepositoryError> {
        let mut links = lock(&self.login_links);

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
            link.target(),
            link.expires_at(),
            Some(at),
        );
        Ok(true)
    }

    async fn count_login_links(
        &self,
        account: AccountId,
        purpose: LinkPurpose,
        since: DateTime<Utc>,
    ) -> Result<usize, RepositoryError> {
        Ok(lock(&self.login_links)
            .iter()
            .filter(|link| link.account() == account && link.purpose() == purpose)
            .filter(|link| link.expires_at() - purpose.lifetime() >= since)
            .count())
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
        email: Email::parse(email).expect("valid email"),
        phone_number: Some("+44 2079460000".parse().expect("valid phone number")),
        details: Some(PersonalDetails {
            job_title: JobTitle::new("Developer").expect("valid job title"),
            birthdate: "1815-12-10".parse().expect("valid birthdate"),
            location: Location::new("United Kingdom", "London").expect("valid location"),
        }),
    }
}

/// Stands in for Casdoor: it knows one user, by the identifier, password and
/// code given, and can be taken away to test the site taking over.
#[derive(Debug, Default)]
pub(crate) struct FakeProvider {
    user: Mutex<Option<FakeUser>>,
    away: AtomicBool,
    codes_sent: Mutex<usize>,
    passwords_set: Mutex<Vec<String>>,
    registered: Mutex<Vec<String>>,
}

#[derive(Debug, Clone)]
struct FakeUser {
    identifier: String,
    password: String,
    code: String,
}

impl FakeProvider {
    pub(crate) const SUBJECT: &str = "7f1c";
    pub(crate) const CODE: &str = "424242";

    pub(crate) fn knows(&self, identifier: &str, password: &str) {
        *lock(&self.user) = Some(FakeUser {
            identifier: identifier.to_owned(),
            password: password.to_owned(),
            code: Self::CODE.to_owned(),
        });
    }

    pub(crate) fn go_away(&self, away: bool) {
        self.away.store(away, Ordering::SeqCst);
    }

    pub(crate) fn codes_sent(&self) -> usize {
        *lock(&self.codes_sent)
    }

    pub(crate) fn registered(&self, email: &str) -> bool {
        lock(&self.registered).iter().any(|known| known == email)
    }

    pub(crate) fn passwords_set(&self) -> Vec<String> {
        lock(&self.passwords_set).clone()
    }

    fn user(&self, identifier: &Identifier) -> Result<FakeUser, ProviderError> {
        if self.away.load(Ordering::SeqCst) {
            return Err(ProviderError::Unreachable("taken away".to_owned()));
        }

        lock(&self.user)
            .clone()
            .filter(|user| user.identifier == identifier.to_string())
            .ok_or_else(|| ProviderError::Refused("unknown user".to_owned()))
    }

    fn identity(user: &FakeUser) -> ProviderIdentity {
        ProviderIdentity {
            subject: Self::SUBJECT.to_owned(),
            username: "ada".to_owned(),
            email: Some(user.identifier.clone()),
        }
    }
}

impl IdentityProvider for FakeProvider {
    fn name(&self) -> &'static str {
        "fake"
    }

    async fn sign_in_with_password(
        &self,
        identifier: &Identifier,
        password: &str,
    ) -> Result<ProviderIdentity, ProviderError> {
        let user = self.user(identifier)?;

        if user.password != password {
            return Err(ProviderError::Refused("wrong password".to_owned()));
        }

        Ok(Self::identity(&user))
    }

    async fn send_code(&self, identifier: &Identifier) -> Result<(), ProviderError> {
        self.user(identifier)?;
        *lock(&self.codes_sent) += 1;
        Ok(())
    }

    async fn sign_in_with_code(
        &self,
        identifier: &Identifier,
        code: &str,
    ) -> Result<ProviderIdentity, ProviderError> {
        let user = self.user(identifier)?;

        if user.code != code {
            return Err(ProviderError::Refused("wrong code".to_owned()));
        }

        Ok(Self::identity(&user))
    }

    async fn register(&self, user: &NewProviderUser) -> Result<ProviderIdentity, ProviderError> {
        if self.away.load(Ordering::SeqCst) {
            return Err(ProviderError::Unreachable("taken away".to_owned()));
        }

        let email = user.email.as_str().to_owned();

        if lock(&self.user)
            .as_ref()
            .is_some_and(|known| known.identifier == email)
        {
            return Err(ProviderError::Refused("the email is taken".to_owned()));
        }

        lock(&self.registered).push(email.clone());
        self.knows(&email, &user.password);
        self.sign_in_with_password(&Identifier::Email(user.email.clone()), &user.password)
            .await
    }

    async fn set_password(
        &self,
        _link: &ProviderLink,
        password: &str,
    ) -> Result<(), ProviderError> {
        if self.away.load(Ordering::SeqCst) {
            return Err(ProviderError::Unreachable("taken away".to_owned()));
        }

        if let Some(user) = lock(&self.user).as_mut() {
            password.clone_into(&mut user.password);
        }

        lock(&self.passwords_set).push(password.to_owned());
        Ok(())
    }
}

/// Counts failed sign-ins in memory.
#[derive(Debug, Default)]
pub(crate) struct InMemoryThrottle {
    failures: Mutex<Vec<(SecretHash, Failures)>>,
}

impl InMemoryThrottle {
    /// How many attempters failed.
    pub(crate) fn len(&self) -> usize {
        lock(&self.failures).len()
    }
}

impl ThrottleRepository for InMemoryThrottle {
    async fn failures(
        &self,
        key: SecretHash,
        now: DateTime<Utc>,
    ) -> Result<Option<Failures>, RepositoryError> {
        Ok(lock(&self.failures)
            .iter()
            .find(|(stored, failures)| *stored == key && now - failures.last_at < Failures::MEMORY)
            .map(|(_, failures)| *failures))
    }

    async fn record_failure(
        &self,
        key: SecretHash,
        now: DateTime<Utc>,
    ) -> Result<Failures, RepositoryError> {
        let mut all = lock(&self.failures);
        let count = all
            .iter()
            .find(|(stored, failures)| *stored == key && now - failures.last_at < Failures::MEMORY)
            .map_or(1, |(_, failures)| failures.count + 1);
        let failures = Failures {
            count,
            last_at: now,
        };
        all.retain(|(stored, _)| *stored != key);
        all.push((key, failures));
        Ok(failures)
    }

    async fn forget(&self, key: SecretHash) -> Result<(), RepositoryError> {
        lock(&self.failures).retain(|(stored, _)| *stored != key);
        Ok(())
    }
}

/// The owner's invitations, in memory, the latest first.
#[derive(Debug, Default)]
pub(crate) struct InMemoryInvitations {
    invitations: Mutex<Vec<identity_domain::invitation::Invitation>>,
}

impl identity_domain::InvitationRepository for InMemoryInvitations {
    async fn save(
        &self,
        invitation: &identity_domain::invitation::Invitation,
    ) -> Result<(), RepositoryError> {
        let mut invitations = lock(&self.invitations);

        if let Some(stored) = invitations
            .iter_mut()
            .find(|stored| stored.id() == invitation.id())
        {
            *stored = invitation.clone();
        } else {
            invitations.insert(0, invitation.clone());
        }

        Ok(())
    }

    async fn find(
        &self,
        id: identity_domain::invitation::InvitationId,
    ) -> Result<Option<identity_domain::invitation::Invitation>, RepositoryError> {
        Ok(lock(&self.invitations)
            .iter()
            .find(|invitation| invitation.id() == id)
            .cloned())
    }

    async fn of_account_to(
        &self,
        account: AccountId,
        resource: Uuid,
    ) -> Result<Vec<identity_domain::invitation::Invitation>, RepositoryError> {
        Ok(lock(&self.invitations)
            .iter()
            .filter(|invitation| {
                invitation.account() == account && invitation.resource() == resource
            })
            .cloned()
            .collect())
    }

    async fn of_account(
        &self,
        account: AccountId,
    ) -> Result<Vec<identity_domain::invitation::Invitation>, RepositoryError> {
        Ok(lock(&self.invitations)
            .iter()
            .filter(|invitation| invitation.account() == account)
            .cloned()
            .collect())
    }

    async fn all(&self) -> Result<Vec<identity_domain::invitation::Invitation>, RepositoryError> {
        Ok(lock(&self.invitations).clone())
    }
}

/// Keeps the invitations and sign-in links it is asked to send.
#[derive(Debug, Default)]
pub(crate) struct RecordingLinks {
    invitations: Mutex<Vec<crate::ports::InvitationMessage>>,
    client_invitations: Mutex<Vec<crate::ports::ClientInvitationMessage>>,
    sign_in_links: Mutex<Vec<crate::ports::SignInLinkMessage>>,
    sign_ups: Mutex<Vec<crate::ports::SignUpMessage>>,
}

impl RecordingLinks {
    pub(crate) fn invitations(&self) -> Vec<crate::ports::InvitationMessage> {
        lock(&self.invitations).clone()
    }

    pub(crate) fn client_invitations(&self) -> Vec<crate::ports::ClientInvitationMessage> {
        lock(&self.client_invitations).clone()
    }

    pub(crate) fn sign_in_links(&self) -> Vec<crate::ports::SignInLinkMessage> {
        lock(&self.sign_in_links).clone()
    }

    pub(crate) fn sign_ups(&self) -> Vec<crate::ports::SignUpMessage> {
        lock(&self.sign_ups).clone()
    }
}

impl crate::ports::LinkSender for RecordingLinks {
    async fn send_invitation(
        &self,
        message: &crate::ports::InvitationMessage,
    ) -> Result<(), DeliveryError> {
        lock(&self.invitations).push(message.clone());
        Ok(())
    }

    async fn send_client_invitation(
        &self,
        message: &crate::ports::ClientInvitationMessage,
    ) -> Result<(), DeliveryError> {
        lock(&self.client_invitations).push(message.clone());
        Ok(())
    }

    async fn send_sign_in_link(
        &self,
        message: &crate::ports::SignInLinkMessage,
    ) -> Result<(), DeliveryError> {
        lock(&self.sign_in_links).push(message.clone());
        Ok(())
    }

    async fn send_sign_up_link(
        &self,
        message: &crate::ports::SignUpMessage,
    ) -> Result<(), DeliveryError> {
        lock(&self.sign_ups).push(message.clone());
        Ok(())
    }
}

/// The search index, in memory: a document answers when one of its folded
/// words begins with the folded text, in the order filed.
#[derive(Debug, Default)]
pub(crate) struct InMemorySearchIndex {
    documents: Mutex<Vec<sk_kernel::SearchDocument>>,
}

impl InMemorySearchIndex {
    pub(crate) fn titles(&self, index: &str) -> Vec<String> {
        lock(&self.documents)
            .iter()
            .filter(|document| document.index == index)
            .map(|document| document.title.clone())
            .collect()
    }
}

impl sk_kernel::SearchIndex for InMemorySearchIndex {
    async fn upsert(
        &self,
        documents: Vec<sk_kernel::SearchDocument>,
    ) -> Result<(), RepositoryError> {
        let mut stored = lock(&self.documents);

        for document in documents {
            stored.retain(|kept| (kept.index, &kept.id) != (document.index, &document.id));
            stored.push(document);
        }

        Ok(())
    }

    async fn remove(&self, index: &'static str, id: &str) -> Result<(), RepositoryError> {
        lock(&self.documents).retain(|kept| (kept.index, kept.id.as_str()) != (index, id));
        Ok(())
    }

    async fn clear(&self, index: &'static str) -> Result<(), RepositoryError> {
        lock(&self.documents).retain(|kept| kept.index != index);
        Ok(())
    }

    async fn search(
        &self,
        query: sk_kernel::SearchQuery,
    ) -> Result<Vec<sk_kernel::SearchHit>, RepositoryError> {
        let text = sk_kernel::search_key(&query.text);
        Ok(lock(&self.documents)
            .iter()
            .filter(|document| document.index == query.index)
            .filter(|document| document.visibility.admits(&query.reader))
            .filter(|document| {
                std::iter::once(&document.title)
                    .chain(&document.terms)
                    .flat_map(|term| {
                        sk_kernel::search_key(term)
                            .split(' ')
                            .map(str::to_owned)
                            .collect::<Vec<_>>()
                    })
                    .any(|word| word.starts_with(&text))
            })
            .take(usize::from(query.limit))
            .map(|document| sk_kernel::SearchHit {
                id: document.id.clone(),
                title: document.title.clone(),
                subtitle: document.subtitle.clone(),
            })
            .collect())
    }
}

/// The sign-ups in progress, in memory.
#[derive(Debug, Default)]
pub(crate) struct InMemorySignUps {
    kept: Mutex<Vec<SignUp>>,
}

impl SignUpRepository for InMemorySignUps {
    async fn insert(&self, sign_up: &SignUp) -> Result<(), RepositoryError> {
        lock(&self.kept).push(sign_up.clone());
        Ok(())
    }

    async fn find(&self, hash: SecretHash) -> Result<Option<SignUp>, RepositoryError> {
        Ok(lock(&self.kept)
            .iter()
            .find(|sign_up| sign_up.hash == hash)
            .cloned())
    }

    async fn finish(&self, hash: SecretHash, at: DateTime<Utc>) -> Result<bool, RepositoryError> {
        let mut kept = lock(&self.kept);
        let open = kept
            .iter_mut()
            .find(|sign_up| sign_up.hash == hash && sign_up.used_at.is_none());
        Ok(open.is_some_and(|sign_up| {
            sign_up.used_at = Some(at);
            true
        }))
    }

    async fn count(&self, email: &Email, since: DateTime<Utc>) -> Result<usize, RepositoryError> {
        Ok(lock(&self.kept)
            .iter()
            .filter(|sign_up| {
                &sign_up.email == email && sign_up.expires_at - SignUp::LIFETIME >= since
            })
            .count())
    }

    async fn erase_expired(&self, before: DateTime<Utc>) -> Result<u64, RepositoryError> {
        lock(&self.kept).retain(|sign_up| sign_up.expires_at >= before);
        Ok(0)
    }
}

/// A provider that recognises whoever it is told: the code is their address,
/// after `?` when it is only claimed.
#[derive(Debug)]
pub(crate) struct FakeSocial;

impl SocialProviders for FakeSocial {
    fn offered(&self) -> impl Future<Output = Vec<SocialProvider>> + Send {
        std::future::ready(Vec::new())
    }

    fn address(&self, _name: &str, _proof: &Secret) -> impl Future<Output = Option<String>> + Send {
        std::future::ready(None)
    }

    fn identify(
        &self,
        answer: &SocialAnswer,
        _proof: &Secret,
    ) -> impl Future<Output = Result<SocialIdentity, ProviderError>> + Send {
        let email = answer.code.trim_start_matches('?').to_owned();
        std::future::ready(Ok(SocialIdentity {
            user: ProviderUser {
                provider: "casdoor".to_owned(),
                subject: format!("id of {email}"),
                username: "octocat".to_owned(),
            },
            email_verified: email == answer.code,
            email,
            first_name: Some("Octo".to_owned()),
            last_name: None,
        }))
    }
}

/// Remembers whom it was asked to rename or erase.
#[derive(Debug, Default)]
pub(crate) struct InMemoryRecords {
    renamed: Mutex<Vec<String>>,
    erased: Mutex<Vec<String>>,
}

impl InMemoryRecords {
    pub(crate) fn renamed(&self) -> Vec<String> {
        lock(&self.renamed).clone()
    }

    pub(crate) fn erased(&self) -> Vec<String> {
        lock(&self.erased).clone()
    }
}

impl PersonalRecords for InMemoryRecords {
    async fn gather(&self, person: &Person) -> Result<Records, RepositoryError> {
        Ok([("email".to_owned(), person.email.clone().into())]
            .into_iter()
            .collect())
    }

    async fn rename(&self, person: &Person) -> Result<(), RepositoryError> {
        lock(&self.renamed).push(person.full_name());
        Ok(())
    }

    async fn erase(&self, person: &Person) -> Result<(), RepositoryError> {
        lock(&self.erased).push(person.email.clone());
        Ok(())
    }
}
