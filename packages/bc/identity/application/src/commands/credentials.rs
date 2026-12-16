//! Signing in with an email address or a phone number, and a password or a
//! one-time code. The answers never tell whether an account exists: an
//! unknown identifier fails like a wrong password, and a code requested for
//! nobody is "sent" all the same.

use std::sync::Arc;

use chrono::Utc;
use identity_domain::access::{
    AccessRepository, Channel, Identifier, OneTimeCode, OneTimeCodeError, Password, PasswordDigest,
};
use identity_domain::{Account, AccountRepository};
use sk_kernel::{Actor, CommandHandler};

use super::sign_in::open_session;
use crate::ports::{CodeMessage, DeliveryError, OneTimeCodeSender};
use crate::{IdentityError, IssuedSecret};

/// Signs in with the account's password.
#[derive(Clone)]
pub struct SignInWithPassword {
    pub identifier: String,
    pub password: String,
}

impl std::fmt::Debug for SignInWithPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignInWithPassword")
            .field("identifier", &self.identifier)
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
}

#[derive(Debug)]
pub struct CredentialsHandler<A, X, S> {
    accounts: Arc<A>,
    access: Arc<X>,
    sender: Arc<S>,
}

impl<A, X, S> CredentialsHandler<A, X, S> {
    pub fn new(accounts: Arc<A>, access: Arc<X>, sender: Arc<S>) -> Self {
        Self {
            accounts,
            access,
            sender,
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

impl<A: AccountRepository, X: AccessRepository, S: Send + Sync> CommandHandler<SignInWithPassword>
    for CredentialsHandler<A, X, S>
{
    type Output = IssuedSecret;
    type Error = IdentityError;

    async fn handle(&self, command: SignInWithPassword) -> Result<IssuedSecret, IdentityError> {
        let identifier: Identifier = command.identifier.parse()?;
        let digest = match find_account(self.accounts.as_ref(), &identifier).await? {
            Some(account) => self
                .access
                .password_of(account.id())
                .await?
                .map(|digest| (account.id(), digest)),
            None => None,
        };
        let Some((account, digest)) = digest else {
            PasswordDigest::verify_nothing(&command.password);
            return Err(IdentityError::InvalidCredentials);
        };
        if !digest.verify(&command.password) {
            return Err(IdentityError::InvalidCredentials);
        }
        open_session(self.access.as_ref(), account).await
    }
}

impl<A: AccountRepository, X: AccessRepository, S: OneTimeCodeSender>
    CommandHandler<RequestSignInCode> for CredentialsHandler<A, X, S>
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: RequestSignInCode) -> Result<(), IdentityError> {
        let identifier: Identifier = command.identifier.parse()?;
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
        let now = Utc::now();
        if let Some(previous) = self.access.latest_one_time_code(account.id()).await?
            && !previous.allows_another(now)
        {
            return Ok(());
        }
        let (code, stored) = OneTimeCode::issue(account.id(), channel, now);
        self.access.replace_one_time_code(&stored).await?;
        let profile = account.profile();
        let to = match channel {
            Channel::Email => profile.email.as_str().to_owned(),
            Channel::Phone => profile.phone_number.to_string(),
        };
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

impl<A: AccountRepository, X: AccessRepository, S: Send + Sync> CommandHandler<SignInWithCode>
    for CredentialsHandler<A, X, S>
{
    type Output = IssuedSecret;
    type Error = IdentityError;

    async fn handle(&self, command: SignInWithCode) -> Result<IssuedSecret, IdentityError> {
        let identifier: Identifier = command.identifier.parse()?;
        let Some(account) = find_account(self.accounts.as_ref(), &identifier).await? else {
            return Err(IdentityError::InvalidOneTimeCode);
        };
        let Some(code) = self.access.latest_one_time_code(account.id()).await? else {
            return Err(IdentityError::InvalidOneTimeCode);
        };
        let now = Utc::now();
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
pub struct SetPasswordHandler<X> {
    access: Arc<X>,
}

impl<X> SetPasswordHandler<X> {
    pub fn new(access: Arc<X>) -> Self {
        Self { access }
    }
}

impl<X: AccessRepository> CommandHandler<SetPassword> for SetPasswordHandler<X> {
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: SetPassword) -> Result<(), IdentityError> {
        let account =
            identity_domain::value_objects::AccountId::from_uuid(command.actor.signed_in()?);
        let digest = Password::new(&command.password)?.hash();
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
        InMemoryAccessRepository, InMemoryAccountRepository, RecordingSender, profile,
    };
    use identity_domain::access::Secret;
    use identity_domain::value_objects::AccountId;

    const PASSWORD: &str = "correct horse battery";

    struct World {
        access: Arc<InMemoryAccessRepository>,
        sender: Arc<RecordingSender>,
        handler: CredentialsHandler<
            InMemoryAccountRepository,
            InMemoryAccessRepository,
            RecordingSender,
        >,
        account: AccountId,
    }

    fn world() -> World {
        let member = Account::register(profile("ada@example.com"));
        let account = member.id();
        let access = Arc::new(InMemoryAccessRepository::default());
        let sender = Arc::new(RecordingSender::default());
        World {
            handler: CredentialsHandler::new(
                Arc::new(InMemoryAccountRepository::with(vec![member])),
                access.clone(),
                sender.clone(),
            ),
            access,
            sender,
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
        SetPasswordHandler::new(world.access.clone())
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
        let handler = SetPasswordHandler::new(world.access.clone());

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
}
