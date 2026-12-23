//! Signing in with an email address or a phone number, and a password or a
//! one-time code. The answers never tell whether an account exists: an
//! unknown identifier fails like a wrong password, and a code requested for
//! nobody is "sent" all the same.
//!
//! When an identity provider is configured, it checks passwords and codes
//! first and the account is linked to its user. The site keeps a copy of the
//! last password the provider accepted and sends its own codes, so it takes
//! over while the provider cannot be reached. The provider has the last word
//! on the accounts it knows: a password it refuses is refused.

use std::sync::Arc;

use chrono::Utc;
use identity_domain::access::{
    AccessRepository, Channel, Identifier, OneTimeCode, OneTimeCodeError, Password, PasswordDigest,
    ProviderLink,
};
use identity_domain::value_objects::AccountId;
use identity_domain::{Account, AccountRepository};
use sk_kernel::{Actor, CommandHandler};

use super::sign_in::open_session;
use crate::ports::{
    CodeMessage, DeliveryError, IdentityProvider, OneTimeCodeSender, ProviderError,
    ProviderIdentity,
};
use crate::{IdentityError, IssuedSecret};

/// Signs in with the account's password.
#[derive(Clone)]
pub struct SignInWithPassword {
    pub identifier: String,
    pub password: String,
    /// The address the attempt comes from, when known.
    pub origin: Option<std::net::IpAddr>,
}

impl std::fmt::Debug for SignInWithPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignInWithPassword")
            .field("identifier", &self.identifier)
            .field("origin", &self.origin)
            .finish_non_exhaustive()
    }
}

/// Sends a one-time code to the email address or the phone number typed.
#[derive(Debug, Clone)]
pub struct RequestSignInCode {
    pub identifier: String,
}

/// Signs in with the one-time code received.
#[derive(Debug, Clone)]
pub struct SignInWithCode {
    pub identifier: String,
    pub code: String,
    /// The address the attempt comes from, when known.
    pub origin: Option<std::net::IpAddr>,
}

#[derive(Debug)]
pub struct CredentialsHandler<A, X, S, P> {
    accounts: Arc<A>,
    access: Arc<X>,
    sender: Arc<S>,
    provider: Arc<P>,
}

impl<A, X, S, P> CredentialsHandler<A, X, S, P> {
    pub fn new(accounts: Arc<A>, access: Arc<X>, sender: Arc<S>, provider: Arc<P>) -> Self {
        Self {
            accounts,
            access,
            sender,
            provider,
        }
    }
}

/// The account an identifier names, if any.
pub(crate) async fn find_account<A: AccountRepository>(
    accounts: &A,
    identifier: &Identifier,
) -> Result<Option<Account>, IdentityError> {
    Ok(match identifier {
        Identifier::Email(email) => accounts.find_by_email(email).await?,
        Identifier::Phone(digits) => accounts.find_by_phone(digits).await?,
    })
}

impl<A: AccountRepository, X: AccessRepository, S, P: IdentityProvider>
    CredentialsHandler<A, X, S, P>
{
    /// The account the provider's user is: the one already linked to it, or
    /// else the one the identifier names, which gets linked. A user the site
    /// has no account for is not let in.
    async fn link(
        &self,
        identity: &ProviderIdentity,
        identifier: &Identifier,
    ) -> Result<Option<AccountId>, IdentityError> {
        let provider = self.provider.name();

        let account = match self
            .access
            .account_linked_to(provider, &identity.subject)
            .await?
        {
            Some(account) => Some(account),
            None => find_account(self.accounts.as_ref(), identifier)
                .await?
                .map(|account| account.id()),
        };

        let Some(account) = account else {
            tracing::warn!(
                provider,
                subject = %identity.subject,
                "the identity provider let in a user the site has no account for"
            );
            return Ok(None);
        };

        let link = ProviderLink::new(account, provider, &identity.subject, &identity.username)?;
        self.access.save_provider_link(&link, Utc::now()).await?;
        Ok(Some(account))
    }

    /// Whether the provider holds the password of the account `identifier`
    /// names.
    async fn is_linked(&self, identifier: &Identifier) -> Result<bool, IdentityError> {
        Ok(
            match find_account(self.accounts.as_ref(), identifier).await? {
                Some(account) => self
                    .access
                    .provider_link(account.id(), self.provider.name())
                    .await?
                    .is_some(),
                None => false,
            },
        )
    }

    /// How to name the account to the provider. The provider may not know a
    /// phone number: once the account is linked, its email address stands
    /// for it, so a phone signs in as well as the email.
    async fn provider_identifier(
        &self,
        identifier: &Identifier,
    ) -> Result<Identifier, IdentityError> {
        if let Identifier::Phone(_) = identifier
            && let Some(account) = find_account(self.accounts.as_ref(), identifier).await?
            && self
                .access
                .provider_link(account.id(), self.provider.name())
                .await?
                .is_some()
        {
            return Ok(Identifier::Email(account.profile().email.clone()));
        }

        Ok(identifier.clone())
    }

    /// Keeps a copy of the password the provider just accepted, to check it
    /// while the provider is away. It is hashed again only when it changed.
    async fn keep_copy(&self, account: AccountId, password: &str) -> Result<(), IdentityError> {
        let current = self.access.password_of(account).await?;

        if !current.is_some_and(|digest| digest.verify(password)) {
            let copy = PasswordDigest::copy_of(password);
            self.access.set_password(account, &copy, Utc::now()).await?;
        }

        Ok(())
    }

    /// Checks the password against the site's own digest.
    async fn sign_in_locally(
        &self,
        identifier: &Identifier,
        password: &str,
    ) -> Result<IssuedSecret, IdentityError> {
        let digest = match find_account(self.accounts.as_ref(), identifier).await? {
            Some(account) => self
                .access
                .password_of(account.id())
                .await?
                .map(|digest| (account.id(), digest)),
            None => None,
        };

        let Some((account, digest)) = digest else {
            PasswordDigest::verify_nothing(password);
            return Err(IdentityError::InvalidCredentials);
        };

        if !digest.verify(password) {
            return Err(IdentityError::InvalidCredentials);
        }

        open_session(self.access.as_ref(), account).await
    }
}

impl<A: AccountRepository, X: AccessRepository, S: Send + Sync, P: IdentityProvider>
    CommandHandler<SignInWithPassword> for CredentialsHandler<A, X, S, P>
{
    type Output = IssuedSecret;
    type Error = IdentityError;

    async fn handle(&self, command: SignInWithPassword) -> Result<IssuedSecret, IdentityError> {
        let identifier: Identifier = command.identifier.parse()?;
        let asked = self.provider_identifier(&identifier).await?;

        match self
            .provider
            .sign_in_with_password(&asked, &command.password)
            .await
        {
            Ok(identity) => {
                let account = self
                    .link(&identity, &identifier)
                    .await?
                    .ok_or(IdentityError::InvalidCredentials)?;
                self.keep_copy(account, &command.password).await?;
                open_session(self.access.as_ref(), account).await
            }
            Err(ProviderError::Refused(_)) if self.is_linked(&identifier).await? => {
                Err(IdentityError::InvalidCredentials)
            }
            Err(_) => self.sign_in_locally(&identifier, &command.password).await,
        }
    }
}

impl<A: AccountRepository, X: AccessRepository, S: OneTimeCodeSender, P: IdentityProvider>
    CommandHandler<RequestSignInCode> for CredentialsHandler<A, X, S, P>
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: RequestSignInCode) -> Result<(), IdentityError> {
        let identifier: Identifier = command.identifier.parse()?;

        if self.provider.send_code(&identifier).await.is_ok() {
            // The provider's code is the one to type: the site's stops working.
            if let Some(account) = find_account(self.accounts.as_ref(), &identifier).await?
                && let Some(previous) = self.access.latest_one_time_code(account.id()).await?
                && previous.is_pending(Utc::now())
            {
                self.access
                    .use_one_time_code(previous.id(), Utc::now())
                    .await?;
            }

            return Ok(());
        }

        let channel = match identifier {
            Identifier::Email(_) => Channel::Email,
            Identifier::Phone(_) => Channel::Phone,
        };

        if !self.sender.sends(channel) {
            return Err(DeliveryError::Unavailable(channel).into());
        }

        let Some(account) = find_account(self.accounts.as_ref(), &identifier).await? else {
            return Ok(());
        };

        let profile = account.profile();

        // An account known by its phone has a phone number.
        let to = match (channel, &profile.phone_number) {
            (Channel::Email, _) => profile.email.as_str().to_owned(),
            (Channel::Phone, Some(phone)) => phone.to_string(),
            (Channel::Phone, None) => return Ok(()),
        };

        let now = Utc::now();

        if let Some(previous) = self.access.latest_one_time_code(account.id()).await?
            && !previous.allows_another(now)
        {
            return Ok(());
        }

        let (code, stored) = OneTimeCode::issue(account.id(), channel, now);
        self.access.replace_one_time_code(&stored).await?;
        self.sender
            .send(&CodeMessage {
                channel,
                to,
                code,
                language: account.language(),
                valid_for_minutes: OneTimeCode::LIFETIME.num_minutes(),
            })
            .await?;
        Ok(())
    }
}

impl<A: AccountRepository, X: AccessRepository, S: Send + Sync, P: IdentityProvider>
    CommandHandler<SignInWithCode> for CredentialsHandler<A, X, S, P>
{
    type Output = IssuedSecret;
    type Error = IdentityError;

    /// A code the site sent and that still works is checked here; any other
    /// is the provider's.
    async fn handle(&self, command: SignInWithCode) -> Result<IssuedSecret, IdentityError> {
        let identifier: Identifier = command.identifier.parse()?;

        let Some(account) = find_account(self.accounts.as_ref(), &identifier).await? else {
            return Err(IdentityError::InvalidOneTimeCode);
        };

        let now = Utc::now();

        let Some(code) = self
            .access
            .latest_one_time_code(account.id())
            .await?
            .filter(|code| code.is_pending(now))
        else {
            let identity = self
                .provider
                .sign_in_with_code(&identifier, &command.code)
                .await
                .map_err(|_| IdentityError::InvalidOneTimeCode)?;
            let account = self
                .link(&identity, &identifier)
                .await?
                .ok_or(IdentityError::InvalidOneTimeCode)?;
            return open_session(self.access.as_ref(), account).await;
        };

        match code.check(&command.code, now) {
            Ok(()) => {}
            Err(OneTimeCodeError::Wrong) => {
                self.access.count_code_attempt(code.id()).await?;
                return Err(IdentityError::InvalidOneTimeCode);
            }
            Err(_) => return Err(IdentityError::InvalidOneTimeCode),
        }

        if !self.access.use_one_time_code(code.id(), now).await? {
            return Err(IdentityError::InvalidOneTimeCode);
        }

        open_session(self.access.as_ref(), account.id()).await
    }
}

/// Sets the password of the account signed in.
#[derive(Clone)]
pub struct SetPassword {
    pub actor: Actor,
    pub password: String,
}

impl std::fmt::Debug for SetPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetPassword")
            .field("actor", &self.actor)
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
pub struct SetPasswordHandler<X, P> {
    access: Arc<X>,
    provider: Arc<P>,
}

impl<X, P> SetPasswordHandler<X, P> {
    pub fn new(access: Arc<X>, provider: Arc<P>) -> Self {
        Self { access, provider }
    }
}

impl<X: AccessRepository, P: IdentityProvider> CommandHandler<SetPassword>
    for SetPasswordHandler<X, P>
{
    type Output = ();
    type Error = IdentityError;

    /// The password of an account linked to the provider is changed there
    /// first, so the two never disagree: while the provider is away, it
    /// cannot be changed.
    async fn handle(&self, command: SetPassword) -> Result<(), IdentityError> {
        let account = AccountId::from_uuid(command.actor.signed_in()?);
        let digest = Password::new(&command.password)?.hash();

        if let Some(link) = self
            .access
            .provider_link(account, self.provider.name())
            .await?
        {
            self.provider.set_password(&link, &command.password).await?;
        }

        Ok(self
            .access
            .set_password(account, &digest, Utc::now())
            .await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        FakeProvider, InMemoryAccessRepository, InMemoryAccountRepository, RecordingSender, profile,
    };
    use identity_domain::access::Secret;

    const PASSWORD: &str = "correct horse battery";

    struct World {
        access: Arc<InMemoryAccessRepository>,
        sender: Arc<RecordingSender>,
        provider: Arc<FakeProvider>,
        handler: CredentialsHandler<
            InMemoryAccountRepository,
            InMemoryAccessRepository,
            RecordingSender,
            FakeProvider,
        >,
        account: AccountId,
    }

    fn world() -> World {
        let member = Account::register(profile("ada@example.com"));
        let account = member.id();
        let access = Arc::new(InMemoryAccessRepository::default());
        let sender = Arc::new(RecordingSender::default());
        let provider = Arc::new(FakeProvider::default());
        World {
            handler: CredentialsHandler::new(
                Arc::new(InMemoryAccountRepository::with(vec![member])),
                access.clone(),
                sender.clone(),
                provider.clone(),
            ),
            access,
            sender,
            provider,
            account,
        }
    }

    fn actor(account: AccountId) -> Actor {
        Actor::Account {
            id: *account.as_uuid(),
            grants: vec![],
        }
    }

    async fn with_password(world: &World) {
        SetPasswordHandler::new(world.access.clone(), world.provider.clone())
            .handle(SetPassword {
                actor: actor(world.account),
                password: PASSWORD.to_owned(),
            })
            .await
            .expect("password set");
    }

    fn password(identifier: &str, password: &str) -> SignInWithPassword {
        SignInWithPassword {
            identifier: identifier.to_owned(),
            password: password.to_owned(),
            origin: None,
        }
    }

    #[tokio::test]
    async fn the_password_signs_in_by_email_or_phone() {
        let world = world();
        with_password(&world).await;

        for identifier in ["ada@example.com", "+44 20 7946 0000", "+442079460000"] {
            let issued = world
                .handler
                .handle(password(identifier, PASSWORD))
                .await
                .expect("signed in");
            let secret = Secret::parse(&issued.secret).expect("a valid secret");
            assert!(world.access.has_session(&secret), "{identifier}");
        }
    }

    #[tokio::test]
    async fn a_wrong_password_and_an_unknown_account_fail_alike() {
        let world = world();
        with_password(&world).await;

        for (identifier, typed) in [
            ("ada@example.com", "wrong horse battery"),
            ("nobody@example.com", PASSWORD),
            ("+33 6 00 00 00 00", PASSWORD),
        ] {
            let result = world.handler.handle(password(identifier, typed)).await;
            assert!(
                matches!(result, Err(IdentityError::InvalidCredentials)),
                "{identifier}"
            );
        }

        assert_eq!(world.access.session_count(), 0);
    }

    #[tokio::test]
    async fn without_a_password_only_codes_and_passkeys_sign_in() {
        let world = world();

        let result = world
            .handler
            .handle(password("ada@example.com", PASSWORD))
            .await;

        assert!(matches!(result, Err(IdentityError::InvalidCredentials)));
    }

    #[tokio::test]
    async fn a_visitor_sets_no_password_and_a_short_one_is_refused() {
        let world = world();
        let handler = SetPasswordHandler::new(world.access.clone(), world.provider.clone());

        let visitor = handler
            .handle(SetPassword {
                actor: Actor::Visitor,
                password: PASSWORD.to_owned(),
            })
            .await;
        let short = handler
            .handle(SetPassword {
                actor: actor(world.account),
                password: "short".to_owned(),
            })
            .await;

        assert!(matches!(visitor, Err(IdentityError::AccessDenied(_))));
        assert!(matches!(short, Err(IdentityError::Validation(_))));
        assert!(
            world
                .access
                .password_of(world.account)
                .await
                .expect("read")
                .is_none()
        );
    }

    fn request(identifier: &str) -> RequestSignInCode {
        RequestSignInCode {
            identifier: identifier.to_owned(),
        }
    }

    fn code(identifier: &str, code: &str) -> SignInWithCode {
        SignInWithCode {
            identifier: identifier.to_owned(),
            code: code.to_owned(),
            origin: None,
        }
    }

    #[tokio::test]
    async fn a_code_sent_by_email_signs_in_once() {
        let world = world();

        world
            .handler
            .handle(request("ada@example.com"))
            .await
            .expect("sent");
        let sent = world.sender.sent();
        let digits = world.sender.last_code();

        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].to, "ada@example.com");
        assert_eq!(sent[0].channel, Channel::Email);
        assert!(
            world
                .handler
                .handle(code("ada@example.com", &digits))
                .await
                .is_ok()
        );
        assert!(matches!(
            world.handler.handle(code("ada@example.com", &digits)).await,
            Err(IdentityError::InvalidOneTimeCode)
        ));
    }

    #[tokio::test]
    async fn five_wrong_codes_exhaust_it() {
        let world = world();
        world
            .handler
            .handle(request("ada@example.com"))
            .await
            .expect("sent");
        let digits = world.sender.last_code();

        let wrong = if digits == "000000" {
            "111111"
        } else {
            "000000"
        };

        for _ in 0..OneTimeCode::MAX_ATTEMPTS {
            assert!(
                world
                    .handler
                    .handle(code("ada@example.com", wrong))
                    .await
                    .is_err()
            );
        }

        assert!(matches!(
            world.handler.handle(code("ada@example.com", &digits)).await,
            Err(IdentityError::InvalidOneTimeCode)
        ));
    }

    #[tokio::test]
    async fn nobody_gets_a_code_but_the_answer_is_the_same() {
        let world = world();

        assert!(
            world
                .handler
                .handle(request("nobody@example.com"))
                .await
                .is_ok()
        );
        assert_eq!(world.sender.sent().len(), 0);
        assert!(matches!(
            world
                .handler
                .handle(code("nobody@example.com", "123456"))
                .await,
            Err(IdentityError::InvalidOneTimeCode)
        ));
    }

    #[tokio::test]
    async fn a_second_code_waits_a_minute() {
        let world = world();

        world
            .handler
            .handle(request("ada@example.com"))
            .await
            .expect("sent");
        world
            .handler
            .handle(request("ada@example.com"))
            .await
            .expect("silently skipped");

        assert_eq!(world.sender.sent().len(), 1);
    }

    #[tokio::test]
    async fn without_a_text_message_service_phones_get_no_code() {
        let world = world();

        let result = world.handler.handle(request("+44 2079460000")).await;
        let unknown = world.handler.handle(request("+33 600000000")).await;

        assert!(matches!(
            result,
            Err(IdentityError::Delivery(DeliveryError::Unavailable(
                Channel::Phone
            )))
        ));
        assert!(matches!(unknown, Err(IdentityError::Delivery(_))));
        assert_eq!(world.sender.sent().len(), 0);
    }

    #[tokio::test]
    async fn an_identifier_must_be_an_email_or_a_phone_number() {
        let world = world();

        assert!(matches!(
            world.handler.handle(request("ada")).await,
            Err(IdentityError::Validation(_))
        ));
    }

    #[tokio::test]
    async fn the_provider_signs_in_links_the_account_and_leaves_a_copy() {
        let world = world();
        world.provider.knows("ada@example.com", "casdoor pass");

        world
            .handler
            .handle(password("ada@example.com", "casdoor pass"))
            .await
            .expect("signed in through the provider");

        let link = world
            .access
            .provider_link(world.account, "fake")
            .await
            .expect("read")
            .expect("linked");
        assert_eq!(link.subject(), FakeProvider::SUBJECT);
        let copy = world
            .access
            .password_of(world.account)
            .await
            .expect("read")
            .expect("a copy");
        assert!(copy.verify("casdoor pass"));
    }

    #[tokio::test]
    async fn a_linked_account_signs_in_at_the_provider_by_phone_too() {
        let world = world();
        world.provider.knows("ada@example.com", "casdoor pass");
        world
            .handler
            .handle(password("ada@example.com", "casdoor pass"))
            .await
            .expect("signed in and linked");
        world
            .provider
            .knows("ada@example.com", "changed at casdoor");

        let by_phone = world
            .handler
            .handle(password("+44 20 7946 0000", "changed at casdoor"))
            .await;
        let old = world
            .handler
            .handle(password("+44 20 7946 0000", "casdoor pass"))
            .await;

        assert!(by_phone.is_ok());
        assert!(matches!(old, Err(IdentityError::InvalidCredentials)));
    }

    #[tokio::test]
    async fn while_the_provider_is_away_the_copy_takes_over() {
        let world = world();
        world.provider.knows("ada@example.com", "casdoor pass");
        world
            .handler
            .handle(password("ada@example.com", "casdoor pass"))
            .await
            .expect("signed in through the provider");
        world.provider.go_away(true);

        let right = world
            .handler
            .handle(password("+44 20 7946 0000", "casdoor pass"))
            .await;
        let wrong = world
            .handler
            .handle(password("ada@example.com", "another pass"))
            .await;

        assert!(right.is_ok());
        assert!(matches!(wrong, Err(IdentityError::InvalidCredentials)));
    }

    #[tokio::test]
    async fn the_provider_has_the_last_word_on_the_accounts_it_knows() {
        let world = world();
        world.provider.knows("ada@example.com", "casdoor pass");
        world
            .handler
            .handle(password("ada@example.com", "casdoor pass"))
            .await
            .expect("signed in through the provider");
        world
            .provider
            .knows("ada@example.com", "changed at casdoor");

        let old = world
            .handler
            .handle(password("ada@example.com", "casdoor pass"))
            .await;

        assert!(matches!(old, Err(IdentityError::InvalidCredentials)));
    }

    #[tokio::test]
    async fn a_provider_user_without_an_account_here_is_not_let_in() {
        let world = world();
        world.provider.knows("grace@example.com", "casdoor pass");

        let result = world
            .handler
            .handle(password("grace@example.com", "casdoor pass"))
            .await;

        assert!(matches!(result, Err(IdentityError::InvalidCredentials)));
        assert_eq!(world.access.session_count(), 0);
    }

    #[tokio::test]
    async fn the_provider_sends_the_code_and_checks_it() {
        let world = world();
        world.provider.knows("ada@example.com", "casdoor pass");

        world
            .handler
            .handle(request("ada@example.com"))
            .await
            .expect("sent");
        let wrong = world
            .handler
            .handle(code("ada@example.com", "000000"))
            .await;
        let right = world
            .handler
            .handle(code("ada@example.com", FakeProvider::CODE))
            .await;

        assert_eq!(world.provider.codes_sent(), 1);
        assert_eq!(world.sender.sent().len(), 0);
        assert!(matches!(wrong, Err(IdentityError::InvalidOneTimeCode)));
        assert!(right.is_ok());
    }

    #[tokio::test]
    async fn while_the_provider_is_away_the_site_sends_its_own_code() {
        let world = world();
        world.provider.knows("ada@example.com", "casdoor pass");
        world.provider.go_away(true);

        world
            .handler
            .handle(request("ada@example.com"))
            .await
            .expect("sent");
        let digits = world.sender.last_code();

        assert_eq!(world.provider.codes_sent(), 0);
        assert!(
            world
                .handler
                .handle(code("ada@example.com", &digits))
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn a_code_from_the_provider_retires_the_one_the_site_sent() {
        let world = world();
        world.provider.knows("ada@example.com", "casdoor pass");
        world.provider.go_away(true);
        world
            .handler
            .handle(request("ada@example.com"))
            .await
            .expect("sent by the site");
        let digits = world.sender.last_code();
        world.provider.go_away(false);

        world
            .handler
            .handle(request("ada@example.com"))
            .await
            .expect("sent by the provider");

        assert!(
            world
                .handler
                .handle(code("ada@example.com", &digits))
                .await
                .is_err()
        );
        assert!(
            world
                .handler
                .handle(code("ada@example.com", FakeProvider::CODE))
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn a_linked_password_changes_at_the_provider_or_not_at_all() {
        let world = world();
        world.provider.knows("ada@example.com", "casdoor pass");
        world
            .handler
            .handle(password("ada@example.com", "casdoor pass"))
            .await
            .expect("linked");
        let handler = SetPasswordHandler::new(world.access.clone(), world.provider.clone());

        world.provider.go_away(true);
        let away = handler
            .handle(SetPassword {
                actor: actor(world.account),
                password: PASSWORD.to_owned(),
            })
            .await;
        world.provider.go_away(false);
        let back = handler
            .handle(SetPassword {
                actor: actor(world.account),
                password: PASSWORD.to_owned(),
            })
            .await;

        assert!(matches!(
            away,
            Err(IdentityError::Provider(ProviderError::Unreachable(_)))
        ));
        assert!(back.is_ok());
        assert_eq!(world.provider.passwords_set(), vec![PASSWORD.to_owned()]);
        assert!(
            world
                .handler
                .handle(password("ada@example.com", PASSWORD))
                .await
                .is_ok()
        );
    }
}
