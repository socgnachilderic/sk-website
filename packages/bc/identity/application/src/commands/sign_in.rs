//! Signing in with a passkey, or with a recovery code that stands in, once,
//! for a lost device; signing out.

use std::sync::Arc;

use chrono::Utc;
use identity_domain::AccountRepository;
use identity_domain::access::{AccessRepository, Identifier, RecoveryCode, Secret, Session};
use identity_domain::value_objects::AccountId;
use sk_kernel::CommandHandler;

use super::credentials::find_account;
use crate::ports::{CeremonyId, Challenge, PasskeyCeremony};
use crate::{IdentityError, IssuedSecret};

/// Starts signing in with a passkey: the challenge for one of the passkeys of
/// the account named by its email address or phone number.
#[derive(Debug, Clone)]
pub struct StartSignIn {
    pub identifier: String,
}

/// Finishes signing in with the browser's signature.
#[derive(Debug, Clone)]
pub struct FinishSignIn {
    pub identifier: String,
    pub ceremony: CeremonyId,
    pub response: String,
}

#[derive(Debug)]
pub struct SignInHandler<A, X, W> {
    accounts: Arc<A>,
    access: Arc<X>,
    ceremony: Arc<W>,
}

impl<A, X, W> SignInHandler<A, X, W> {
    pub fn new(accounts: Arc<A>, access: Arc<X>, ceremony: Arc<W>) -> Self {
        Self {
            accounts,
            access,
            ceremony,
        }
    }
}

impl<A: AccountRepository, X: AccessRepository, W> SignInHandler<A, X, W> {
    async fn passkeys_of(
        &self,
        identifier: &str,
    ) -> Result<Vec<identity_domain::access::Passkey>, IdentityError> {
        let identifier: Identifier = identifier.parse()?;
        let account = find_account(self.accounts.as_ref(), &identifier)
            .await?
            .ok_or(IdentityError::NoPasskey)?;
        let passkeys = self.access.passkeys_of(account.id()).await?;

        if passkeys.is_empty() {
            return Err(IdentityError::NoPasskey);
        }

        Ok(passkeys)
    }
}

impl<A: AccountRepository, X: AccessRepository, W: PasskeyCeremony> CommandHandler<StartSignIn>
    for SignInHandler<A, X, W>
{
    type Output = Challenge;
    type Error = IdentityError;

    async fn handle(&self, command: StartSignIn) -> Result<Challenge, IdentityError> {
        let passkeys = self.passkeys_of(&command.identifier).await?;
        Ok(self.ceremony.start_authentication(&passkeys)?)
    }
}

impl<A: AccountRepository, X: AccessRepository, W: PasskeyCeremony> CommandHandler<FinishSignIn>
    for SignInHandler<A, X, W>
{
    type Output = IssuedSecret;
    type Error = IdentityError;

    async fn handle(&self, command: FinishSignIn) -> Result<IssuedSecret, IdentityError> {
        let passkeys = self.passkeys_of(&command.identifier).await?;
        let used =
            self.ceremony
                .finish_authentication(command.ceremony, &command.response, &passkeys)?;
        let passkey = passkeys
            .iter()
            .find(|passkey| passkey.id == used.passkey)
            .ok_or(IdentityError::NoPasskey)?;
        let now = Utc::now();
        self.access
            .passkey_used(passkey.id, used.updated.as_ref(), now)
            .await?;
        open_session(self.access.as_ref(), passkey.account).await
    }
}

/// Signs in with a printed recovery code, which then stops working.
#[derive(Debug, Clone)]
pub struct SignInWithRecoveryCode {
    pub code: String,
    /// The address the attempt comes from, when known.
    pub origin: Option<std::net::IpAddr>,
}

/// Ends a session.
#[derive(Debug, Clone)]
pub struct SignOut {
    pub session: Secret,
}

#[derive(Debug)]
pub struct SessionHandler<X> {
    access: Arc<X>,
}

impl<X> SessionHandler<X> {
    pub fn new(access: Arc<X>) -> Self {
        Self { access }
    }
}

impl<X: AccessRepository> CommandHandler<SignInWithRecoveryCode> for SessionHandler<X> {
    type Output = IssuedSecret;
    type Error = IdentityError;

    async fn handle(&self, command: SignInWithRecoveryCode) -> Result<IssuedSecret, IdentityError> {
        let code =
            RecoveryCode::parse(&command.code).map_err(|_| IdentityError::InvalidRecoveryCode)?;
        let account = self
            .access
            .use_recovery_code(code.hash(), Utc::now())
            .await?
            .ok_or(IdentityError::InvalidRecoveryCode)?;
        open_session(self.access.as_ref(), account).await
    }
}

impl<X: AccessRepository> CommandHandler<SignOut> for SessionHandler<X> {
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: SignOut) -> Result<(), IdentityError> {
        Ok(self.access.delete_session(command.session.hash()).await?)
    }
}

pub(crate) async fn open_session<X: AccessRepository>(
    access: &X,
    account: AccountId,
) -> Result<IssuedSecret, IdentityError> {
    let (secret, session) = Session::open(account, Utc::now());
    access.insert_session(&session).await?;
    Ok(IssuedSecret {
        secret: secret.expose().to_owned(),
        expires_at: session.expires_at(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        FakeCeremony, InMemoryAccessRepository, InMemoryAccountRepository, profile,
    };
    use identity_domain::Account;
    use identity_domain::access::RecoveryCodes;

    fn handlers() -> (
        Arc<InMemoryAccessRepository>,
        SignInHandler<InMemoryAccountRepository, InMemoryAccessRepository, FakeCeremony>,
        SessionHandler<InMemoryAccessRepository>,
        AccountId,
    ) {
        let owner = Account::register_owner(profile("owner@example.com"));
        let id = owner.id();
        let accounts = Arc::new(InMemoryAccountRepository::with(vec![owner]));
        let access = Arc::new(InMemoryAccessRepository::default());
        (
            access.clone(),
            SignInHandler::new(accounts, access.clone(), Arc::new(FakeCeremony)),
            SessionHandler::new(access),
            id,
        )
    }

    fn start() -> StartSignIn {
        StartSignIn {
            identifier: "owner@example.com".to_owned(),
        }
    }

    #[tokio::test]
    async fn the_owner_signs_in_with_a_passkey() {
        let (access, sign_in, _, owner) = handlers();
        access.add_passkey(owner);

        let challenge = sign_in.handle(start()).await.expect("challenge");
        let session = sign_in
            .handle(FinishSignIn {
                identifier: "+44 2079460000".to_owned(),
                ceremony: challenge.ceremony,
                response: FakeCeremony::VALID.to_owned(),
            })
            .await
            .expect("signed in");

        let secret = Secret::parse(&session.secret).expect("a valid secret");
        assert!(access.has_session(&secret));
        assert!(access.passkeys(owner)[0].last_used_at.is_some());
    }

    #[tokio::test]
    async fn a_forged_signature_opens_nothing() {
        let (access, sign_in, _, owner) = handlers();
        access.add_passkey(owner);
        let challenge = sign_in.handle(start()).await.expect("challenge");

        let result = sign_in
            .handle(FinishSignIn {
                identifier: "owner@example.com".to_owned(),
                ceremony: challenge.ceremony,
                response: "forged".to_owned(),
            })
            .await;

        assert!(matches!(result, Err(IdentityError::Ceremony(_))));
        assert_eq!(access.session_count(), 0);
    }

    #[tokio::test]
    async fn without_passkey_there_is_nothing_to_sign_in_with() {
        let (_, sign_in, _, _) = handlers();

        assert!(matches!(
            sign_in.handle(start()).await,
            Err(IdentityError::NoPasskey)
        ));
        assert!(matches!(
            sign_in
                .handle(StartSignIn {
                    identifier: "nobody@example.com".to_owned()
                })
                .await,
            Err(IdentityError::NoPasskey)
        ));
    }

    #[tokio::test]
    async fn a_recovery_code_serves_once() {
        let (access, _, sessions, owner) = handlers();
        let codes = RecoveryCodes::generate();
        access
            .replace_recovery_codes(owner, &codes.hashes(), Utc::now())
            .await
            .expect("codes stored");
        let code = codes.codes()[3].printed();

        let first = sessions
            .handle(SignInWithRecoveryCode {
                code: code.clone(),
                origin: None,
            })
            .await;
        let second = sessions
            .handle(SignInWithRecoveryCode { code, origin: None })
            .await;

        assert!(first.is_ok());
        assert!(matches!(second, Err(IdentityError::InvalidRecoveryCode)));
        assert_eq!(access.unused_recovery_codes(owner).await.expect("count"), 9);
    }

    #[tokio::test]
    async fn an_unknown_recovery_code_is_refused() {
        let (_, _, sessions, _) = handlers();

        for code in ["ABCD-EFGH-JKMN", "nonsense"] {
            let result = sessions
                .handle(SignInWithRecoveryCode {
                    code: code.to_owned(),
                    origin: None,
                })
                .await;
            assert!(
                matches!(result, Err(IdentityError::InvalidRecoveryCode)),
                "{code}"
            );
        }
    }

    #[tokio::test]
    async fn signing_out_ends_the_session() {
        let (access, _, sessions, owner) = handlers();
        let issued = open_session(access.as_ref(), owner).await.expect("session");
        let secret = Secret::parse(&issued.secret).expect("a valid secret");

        sessions
            .handle(SignOut {
                session: secret.clone(),
            })
            .await
            .expect("signed out");

        assert!(!access.has_session(&secret));
    }
}
