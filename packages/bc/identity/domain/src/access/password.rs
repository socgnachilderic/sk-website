use std::fmt;
use std::sync::LazyLock;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};

use crate::ValidationError;

/// A new password, as its owner chose it. Only its hash is ever kept.
#[derive(Clone, PartialEq, Eq)]
pub struct Password(String);

impl Password {
    /// Long enough to resist guessing; no composition rules, which push people
    /// toward predictable patterns (NIST SP 800-63B).
    pub const MIN_LENGTH: usize = 12;
    /// Argon2 accepts more, but nobody types this much.
    pub const MAX_LENGTH: usize = 128;

    /// # Errors
    ///
    /// [`ValidationError::WeakPassword`] when shorter than [`Self::MIN_LENGTH`]
    /// or longer than [`Self::MAX_LENGTH`] characters.
    pub fn new(value: &str) -> Result<Self, ValidationError> {
        let length = value.chars().count();

        if !(Self::MIN_LENGTH..=Self::MAX_LENGTH).contains(&length) {
            return Err(ValidationError::WeakPassword {
                min: Self::MIN_LENGTH,
                max: Self::MAX_LENGTH,
            });
        }

        Ok(Self(value.to_owned()))
    }

    /// Argon2id with a random salt, as a PHC string.
    ///
    /// # Panics
    ///
    /// When the operating system has no random source for the salt, which no
    /// supported platform lacks.
    pub fn hash(&self) -> PasswordDigest {
        PasswordDigest::of(&self.0)
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password(…)")
    }
}

/// A password's Argon2 hash, in PHC form (`$argon2id$v=19$…`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordDigest(String);

impl PasswordDigest {
    fn of(password: &str) -> Self {
        let hash = Argon2::default()
            .hash_password(password.as_bytes())
            .expect("Argon2 hashes any password with its default parameters");
        Self(hash.to_string())
    }

    /// The digest of a password an identity provider has just accepted: a
    /// copy kept to check it while the provider cannot be reached. The
    /// provider's rules made it, so the site's own length rule is not applied.
    ///
    /// # Panics
    ///
    /// When the operating system has no random source for the salt, which no
    /// supported platform lacks.
    pub fn copy_of(accepted: &str) -> Self {
        Self::of(accepted)
    }

    /// A digest read back from storage.
    pub fn restore(phc: String) -> Self {
        Self(phc)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether `candidate` is the password. A digest that cannot be read
    /// matches nothing.
    pub fn verify(&self, candidate: &str) -> bool {
        PasswordHash::new(&self.0).is_ok_and(|hash| {
            Argon2::default()
                .verify_password(candidate.as_bytes(), &hash)
                .is_ok()
        })
    }

    /// Spends the time of a real check when there is no digest to check
    /// against, so the answer's delay does not tell whether an account
    /// exists or has a password.
    pub fn verify_nothing(candidate: &str) {
        static DECOY: LazyLock<PasswordDigest> = LazyLock::new(|| {
            Password::new("a decoy that no account uses")
                .expect("long enough")
                .hash()
        });
        let _ = DECOY.verify(candidate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_password_matches_its_digest_only() {
        let digest = Password::new("correct horse battery")
            .expect("valid")
            .hash();

        assert!(digest.as_str().starts_with("$argon2id$"));
        assert!(digest.verify("correct horse battery"));
        assert!(!digest.verify("correct horse battery "));
        assert!(!PasswordDigest::restore("garbage".to_owned()).verify("anything"));
    }

    #[test]
    fn two_digests_of_one_password_differ() {
        let password = Password::new("correct horse battery").expect("valid");

        assert_ne!(password.hash(), password.hash());
    }

    #[test]
    fn a_password_needs_twelve_characters() {
        assert!(Password::new("eleven chrs").is_err());
        assert!(Password::new("twelve chars").is_ok());
        assert!(Password::new(&"x".repeat(129)).is_err());
        assert_eq!(
            format!("{:?}", Password::new("twelve chars").expect("valid")),
            "Password(…)"
        );
    }
}
