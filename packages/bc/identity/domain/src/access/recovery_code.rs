use super::SecretHash;
use crate::ValidationError;

/// How many codes the owner prints at once.
pub const RECOVERY_CODE_COUNT: usize = 10;

/// Crockford's base 32: no I, L, O or U, so a printed code reads without doubt.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// Characters in a code: 12 × 5 bits = 60 bits, written in three groups of four.
const CODE_CHARS: usize = 12;

/// A code printed on paper that signs the owner in once, when their passkeys
/// are lost. The website keeps its hash only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryCode(String);

impl RecoveryCode {
    /// Reads a code typed by someone: case, spaces and dashes do not matter,
    /// and the letters mistaken for digits are read as those digits.
    ///
    /// # Errors
    ///
    /// [`ValidationError::InvalidRecoveryCode`] when it cannot be a code.
    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        let code: String = value
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .map(|c| match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                other => other,
            })
            .collect();

        if code.len() == CODE_CHARS && code.bytes().all(|b| ALPHABET.contains(&b)) {
            Ok(Self(code))
        } else {
            Err(ValidationError::InvalidRecoveryCode)
        }
    }

    /// As printed: `ABCD-EFGH-JKMN`.
    pub fn printed(&self) -> String {
        let (first, rest) = self.0.split_at(4);
        let (second, third) = rest.split_at(4);
        format!("{first}-{second}-{third}")
    }

    pub fn hash(&self) -> SecretHash {
        SecretHash::of(self.0.as_bytes())
    }
}

/// A new set of codes, replacing the previous one.
#[derive(Debug, Clone)]
pub struct RecoveryCodes(Vec<RecoveryCode>);

impl RecoveryCodes {
    /// # Panics
    ///
    /// When the operating system has no random source.
    pub fn generate() -> Self {
        let codes = (0..RECOVERY_CODE_COUNT)
            .map(|_| {
                let mut bytes = [0_u8; CODE_CHARS];
                getrandom::fill(&mut bytes).expect("the operating system provides random bytes");
                // 256 is a multiple of 32: taking the low five bits is unbiased.
                RecoveryCode(
                    bytes
                        .iter()
                        .map(|b| char::from(ALPHABET[usize::from(b % 32)]))
                        .collect(),
                )
            })
            .collect();
        Self(codes)
    }

    pub fn codes(&self) -> &[RecoveryCode] {
        &self.0
    }

    pub fn hashes(&self) -> Vec<SecretHash> {
        self.0.iter().map(RecoveryCode::hash).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_distinct_printable_codes() {
        let codes = RecoveryCodes::generate();
        let printed: Vec<String> = codes.codes().iter().map(RecoveryCode::printed).collect();

        assert_eq!(printed.len(), RECOVERY_CODE_COUNT);

        for code in &printed {
            assert_eq!(
                RecoveryCode::parse(code).map(|c| c.printed()),
                Ok(code.clone())
            );
        }

        let mut unique = printed.clone();
        unique.dedup();
        assert_eq!(unique.len(), printed.len());
    }

    #[test]
    fn reads_a_code_as_typed() {
        let code = RecoveryCode::parse("abcd efgh-jkmn").expect("valid code");

        assert_eq!(code.printed(), "ABCD-EFGH-JKMN");
        assert_eq!(
            RecoveryCode::parse("ABCD-EFGH-JKMO").map(|c| c.printed()),
            Ok("ABCD-EFGH-JKM0".to_owned())
        );
        assert_eq!(
            code.hash(),
            RecoveryCode::parse("ABCDEFGHJKMN")
                .expect("valid code")
                .hash()
        );
    }

    #[test]
    fn rejects_what_cannot_be_a_code() {
        for value in ["", "ABCD-EFGH", "ABCD-EFGH-JKMN-PQRS", "ABCD-EFGH-JKM!"] {
            assert!(RecoveryCode::parse(value).is_err(), "{value}");
        }
    }
}
