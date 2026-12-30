//! What gives access to an account: a password, a one-time code sent by email
//! or text message, a passkey, a recovery code printed by the owner, or a
//! secret sent once (a session cookie, a sign-in link). Secrets are only ever
//! stored as their hash. An account may also be linked to its identity at an
//! outside identity provider, which then checks passwords and codes first.
//! Whoever keeps failing to sign in is slowed down.

mod identifier;
mod login_link;
mod one_time_code;
mod passkey;
mod password;
mod provider_link;
mod recovery_code;
mod repository;
mod secret;
mod session;
mod sign_up;
mod throttle;

pub use identifier::{Identifier, PhoneDigits};
pub use login_link::{LinkPurpose, LoginLink, LoginLinkError};
pub use one_time_code::{Channel, OneTimeCode, OneTimeCodeError};
pub use passkey::{Passkey, PasskeyId, PasskeyName, StoredCredential};
pub use password::{Password, PasswordDigest};
pub use provider_link::ProviderLink;
pub use recovery_code::{RECOVERY_CODE_COUNT, RecoveryCode, RecoveryCodes};
pub use repository::AccessRepository;
pub use secret::{Secret, SecretHash};
pub use session::Session;
pub use sign_up::{ProviderUser, SignUp, SignUpRepository};
pub use throttle::{Attempter, Failures, ThrottleRepository};
