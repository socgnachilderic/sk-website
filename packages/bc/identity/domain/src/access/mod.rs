//! What gives access to an account: a secret sent once (a session cookie, a
//! sign-in link), a passkey, or a recovery code printed by the owner. Secrets
//! are only ever stored as their hash.

mod login_link;
mod passkey;
mod recovery_code;
mod repository;
mod secret;
mod session;

pub use login_link::{LinkPurpose, LoginLink, LoginLinkError};
pub use passkey::{Passkey, PasskeyId, PasskeyName, StoredCredential};
pub use recovery_code::{RECOVERY_CODE_COUNT, RecoveryCode, RecoveryCodes};
pub use repository::AccessRepository;
pub use secret::{Secret, SecretHash};
pub use session::Session;
