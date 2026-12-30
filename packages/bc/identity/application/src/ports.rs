//! Ports of the application layer other than storage.

use identity_domain::Account;
use identity_domain::access::{
    Channel, Identifier, Passkey, PasskeyId, ProviderLink, Secret, StoredCredential,
};
use identity_domain::value_objects::AccountId;
use uuid::Uuid;

/// One WebAuthn exchange in progress: the browser signs the challenge, then
/// sends the answer back with this identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CeremonyId(pub Uuid);

impl std::fmt::Display for CeremonyId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::str::FromStr for CeremonyId {
    type Err = CeremonyError;

    /// Reads the identifier a browser sends back; anything else names no
    /// exchange.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(value)
            .map(Self)
            .map_err(|_| CeremonyError::Unknown)
    }
}

/// What the browser needs to create or use a passkey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Challenge {
    pub ceremony: CeremonyId,
    /// The WebAuthn options, as JSON, for `navigator.credentials`.
    pub options: String,
}

/// A passkey the browser just created, verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCredential {
    pub credential_id: Vec<u8>,
    pub credential: StoredCredential,
}

/// The passkey a browser signed in with, verified, and its new counters when
/// they moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsedPasskey {
    pub passkey: PasskeyId,
    pub updated: Option<StoredCredential>,
}

/// Why a WebAuthn exchange failed. The details go to the log only.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CeremonyError {
    #[error("no exchange in progress under this identifier, or it expired")]
    Unknown,
    #[error("too many exchanges in progress")]
    Busy,
    #[error("the browser's answer does not verify: {0}")]
    Rejected(String),
}

/// Creates passkeys and checks signatures: the WebAuthn protocol, behind a
/// port so the use cases can be tested without a browser. The adapter keeps
/// each exchange in progress until it is finished or expires.
pub trait PasskeyCeremony: Send + Sync {
    /// # Errors
    ///
    /// [`CeremonyError`] when no exchange can start.
    fn start_registration(
        &self,
        account: &Account,
        existing: &[Passkey],
    ) -> Result<Challenge, CeremonyError>;

    /// # Errors
    ///
    /// [`CeremonyError`] when the exchange is unknown, was started for another
    /// account, or the answer does not verify.
    fn finish_registration(
        &self,
        ceremony: CeremonyId,
        account: AccountId,
        response: &str,
    ) -> Result<NewCredential, CeremonyError>;

    /// # Errors
    ///
    /// [`CeremonyError`] when no exchange can start.
    fn start_authentication(&self, passkeys: &[Passkey]) -> Result<Challenge, CeremonyError>;

    /// # Errors
    ///
    /// [`CeremonyError`] when the exchange is unknown or the signature does not
    /// verify against one of `passkeys`.
    fn finish_authentication(
        &self,
        ceremony: CeremonyId,
        response: &str,
        passkeys: &[Passkey],
    ) -> Result<UsedPasskey, CeremonyError>;
}

/// A one-time code to send, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeMessage {
    pub channel: Channel,
    /// The email address or the phone number, as the account holds it.
    pub to: String,
    pub code: String,
    /// The language the account reads.
    pub language: sk_kernel::Language,
    pub valid_for_minutes: i64,
}

/// Why a one-time code was not sent.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DeliveryError {
    /// No service sends on this channel yet.
    #[error("codes cannot be sent by {}", .0.code())]
    Unavailable(Channel),
    #[error("the code could not be sent: {0}")]
    Failed(String),
}

/// Sends one-time codes by email or text message: an outside service behind
/// a port, so the use cases can be tested without one.
pub trait OneTimeCodeSender: Send + Sync {
    /// Whether codes can be sent on `channel`. Asked before looking the
    /// account up, so the answer is the same whether it exists or not.
    fn sends(&self, channel: Channel) -> bool;

    fn send(
        &self,
        message: &CodeMessage,
    ) -> impl std::future::Future<Output = Result<(), DeliveryError>> + Send;
}

/// The user an identity provider has just recognised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderIdentity {
    /// The provider's stable identifier of the user (its `sub` claim).
    pub subject: String,
    /// The name the provider knows the user by.
    pub username: String,
    pub email: Option<String>,
}

/// A user to create at the identity provider.
#[derive(Clone)]
pub struct NewProviderUser {
    pub email: identity_domain::value_objects::Email,
    pub first_name: String,
    pub last_name: String,
    pub password: String,
}

impl std::fmt::Debug for NewProviderUser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NewProviderUser")
            .field("email", &self.email)
            .finish_non_exhaustive()
    }
}

/// Why an identity provider did not recognise the user.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProviderError {
    /// The provider answered: wrong password or code, or no such user.
    #[error("the identity provider refused: {0}")]
    Refused(String),
    /// The provider could not be reached or its answer could not be read: the
    /// site's own mechanism takes over until it is back.
    #[error("the identity provider cannot be reached: {0}")]
    Unreachable(String),
}

/// An outside identity provider (Casdoor today) that checks passwords and
/// one-time codes. The site keeps its own accounts and sessions: the provider
/// only says who signed in, so it can be replaced by another adapter, or be
/// away, without losing anyone.
pub trait IdentityProvider: Send + Sync {
    /// The name stored with the accounts' links (`casdoor`).
    fn name(&self) -> &'static str;

    /// # Errors
    ///
    /// [`ProviderError::Refused`] for a wrong password or an unknown user.
    fn sign_in_with_password(
        &self,
        identifier: &Identifier,
        password: &str,
    ) -> impl std::future::Future<Output = Result<ProviderIdentity, ProviderError>> + Send;

    /// Has the provider send a one-time code to the email address or phone.
    ///
    /// # Errors
    ///
    /// [`ProviderError::Refused`] when it knows no such user.
    fn send_code(
        &self,
        identifier: &Identifier,
    ) -> impl std::future::Future<Output = Result<(), ProviderError>> + Send;

    /// # Errors
    ///
    /// [`ProviderError::Refused`] for a wrong or expired code.
    fn sign_in_with_code(
        &self,
        identifier: &Identifier,
        code: &str,
    ) -> impl std::future::Future<Output = Result<ProviderIdentity, ProviderError>> + Send;

    /// Creates a user at the provider, then signs it in to learn who it is.
    ///
    /// # Errors
    ///
    /// [`ProviderError::Refused`] when the provider already has a user with
    /// this email address, or refuses the password.
    fn register(
        &self,
        user: &NewProviderUser,
    ) -> impl std::future::Future<Output = Result<ProviderIdentity, ProviderError>> + Send;

    /// Replaces the password of a linked user.
    ///
    /// # Errors
    ///
    /// [`ProviderError`] when the provider refuses or cannot be reached.
    fn set_password(
        &self,
        link: &ProviderLink,
        password: &str,
    ) -> impl std::future::Future<Output = Result<(), ProviderError>> + Send;
}

/// An account people may already have elsewhere (Google, GitHub), which the
/// identity provider takes them in with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialProvider {
    /// Its name at the identity provider.
    pub name: String,
    /// The name people know it by.
    pub label: String,
}

/// Someone who has just signed in at the identity provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialIdentity {
    pub user: identity_domain::access::ProviderUser,
    pub email: String,
    /// Whether the address is known to be theirs, or only claimed.
    pub email_verified: bool,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

/// What the identity provider sent the browser back with.
#[derive(Debug, Clone)]
pub struct SocialAnswer {
    pub code: String,
    pub state: String,
}

/// Signing in or up with an account held elsewhere, through the identity
/// provider: it alone knows Google, GitHub and their keys.
pub trait SocialProviders: Send + Sync {
    /// The accounts one may sign in with; none while the provider is away.
    fn offered(&self) -> impl std::future::Future<Output = Vec<SocialProvider>> + Send;

    /// Where to send the browser to sign in with the account `name`, or
    /// `None` when it is not offered. `proof` stays in this browser: only the
    /// one that left can come back.
    fn address(
        &self,
        name: &str,
        proof: &Secret,
    ) -> impl std::future::Future<Output = Option<String>> + Send;

    /// # Errors
    ///
    /// [`ProviderError::Refused`] when the answer does not fit `proof`.
    fn identify(
        &self,
        answer: &SocialAnswer,
        proof: &Secret,
    ) -> impl std::future::Future<Output = Result<SocialIdentity, ProviderError>> + Send;
}

/// The email leading someone new to the end of their sign-up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignUpMessage {
    pub to: String,
    pub secret: String,
    pub language: sk_kernel::Language,
    pub valid_for_minutes: i64,
}

/// The email inviting a recruiter to read what the owner prepared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationMessage {
    pub to: String,
    /// The recruiter's first name, to greet them.
    pub recruiter: String,
    /// The owner's full name, who invites.
    pub owner: String,
    /// What is sent: the presentation's title.
    pub label: String,
    /// The secret of the link that opens it.
    pub secret: String,
    pub language: sk_kernel::Language,
    pub link_valid_for_days: i64,
    pub access_until: chrono::DateTime<chrono::Utc>,
}

/// The email carrying a sign-in link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignInLinkMessage {
    pub to: String,
    pub name: String,
    pub secret: String,
    pub language: sk_kernel::Language,
    pub valid_for_minutes: i64,
}

/// The email inviting someone into a client's space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientInvitationMessage {
    pub to: String,
    /// The first name of the person invited, to greet them.
    pub name: String,
    /// The full name of who invites: the owner, or a colleague.
    pub inviter: String,
    /// The owner's full name, who does the work.
    pub owner: String,
    pub organisation: String,
    pub secret: String,
    pub language: sk_kernel::Language,
    pub link_valid_for_days: i64,
}

/// Sends invitations and sign-in links by email: an outside service behind
/// a port. The adapter knows the site's address, and builds the link from
/// the secret.
pub trait LinkSender: Send + Sync {
    fn send_invitation(
        &self,
        message: &InvitationMessage,
    ) -> impl std::future::Future<Output = Result<(), DeliveryError>> + Send;

    fn send_client_invitation(
        &self,
        message: &ClientInvitationMessage,
    ) -> impl std::future::Future<Output = Result<(), DeliveryError>> + Send;

    fn send_sign_in_link(
        &self,
        message: &SignInLinkMessage,
    ) -> impl std::future::Future<Output = Result<(), DeliveryError>> + Send;

    fn send_sign_up_link(
        &self,
        message: &SignUpMessage,
    ) -> impl std::future::Future<Output = Result<(), DeliveryError>> + Send;
}
