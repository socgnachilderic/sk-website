use serde::{Deserialize, Serialize};

use crate::i18n::{Locale, td_string};
use crate::shared::i18n::Date;

/// Why signing in or registering a passkey did not go through, as the page
/// tells it. The details stay in the server's log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum AccessFailure {
    LinkUsed,
    LinkExpired,
    LinkUnknown,
    SessionEnded,
    NoPasskey,
    PasskeyFailed,
    Unsupported,
    RecoveryCodeInvalid,
    IdentifierInvalid,
    InvalidCredentials,
    OneTimeCodeInvalid,
    PhoneUnavailable,
    EmailUnavailable,
    DeliveryFailed,
    WeakPassword,
    PasswordProviderAway,
    ProfileInvalid,
    PasswordsDiffer,
    AlreadySetUp,
    ProviderAccountTaken,
    Busy,
    Unexpected,
}

impl AccessFailure {
    /// What the page says, in `locale`.
    pub(crate) fn message(self, locale: Locale) -> &'static str {
        match self {
            Self::LinkUsed => td_string!(locale, sign_in.errors.link_used),
            Self::LinkExpired => td_string!(locale, sign_in.errors.link_expired),
            Self::LinkUnknown => td_string!(locale, sign_in.errors.link_unknown),
            Self::SessionEnded => td_string!(locale, sign_in.errors.session_ended),
            Self::NoPasskey => td_string!(locale, sign_in.errors.no_passkey),
            Self::PasskeyFailed => td_string!(locale, sign_in.errors.passkey_failed),
            Self::Unsupported => td_string!(locale, sign_in.errors.unsupported),
            Self::RecoveryCodeInvalid => td_string!(locale, sign_in.errors.recovery_code_invalid),
            Self::IdentifierInvalid => td_string!(locale, sign_in.errors.identifier_invalid),
            Self::InvalidCredentials => td_string!(locale, sign_in.errors.invalid_credentials),
            Self::OneTimeCodeInvalid => td_string!(locale, sign_in.errors.one_time_code_invalid),
            Self::PhoneUnavailable => td_string!(locale, sign_in.errors.phone_unavailable),
            Self::EmailUnavailable => td_string!(locale, sign_in.errors.email_unavailable),
            Self::DeliveryFailed => td_string!(locale, sign_in.errors.delivery_failed),
            Self::WeakPassword => td_string!(locale, sign_in.errors.weak_password),
            Self::PasswordProviderAway => {
                td_string!(locale, sign_in.errors.password_provider_away)
            }
            Self::ProfileInvalid => td_string!(locale, sign_in.errors.profile_invalid),
            Self::PasswordsDiffer => td_string!(locale, sign_in.errors.passwords_differ),
            Self::AlreadySetUp => td_string!(locale, sign_in.errors.already_set_up),
            Self::ProviderAccountTaken => {
                td_string!(locale, sign_in.errors.provider_account_taken)
            }
            Self::Busy => td_string!(locale, sign_in.errors.busy),
            Self::Unexpected => td_string!(locale, sign_in.errors.unexpected),
        }
    }

    /// Why a sign-in link was refused, as the sign-in page is told
    /// (`?link=…`).
    #[cfg(feature = "ssr")]
    pub(crate) fn link_reason(self) -> &'static str {
        match self {
            Self::LinkUsed => "used",
            Self::LinkExpired => "expired",
            _ => "invalid",
        }
    }

    /// The failure a refused sign-in link was redirected with.
    pub(crate) fn from_link_reason(reason: &str) -> Self {
        match reason {
            "used" => Self::LinkUsed,
            "expired" => Self::LinkExpired,
            _ => Self::LinkUnknown,
        }
    }
}

#[cfg(feature = "ssr")]
impl From<identity_application::IdentityError> for AccessFailure {
    fn from(error: identity_application::IdentityError) -> Self {
        use identity_application::IdentityError;
        use identity_application::ports::{CeremonyError, DeliveryError};
        use identity_domain::ValidationError;
        use identity_domain::access::{Channel, LoginLinkError};

        match error {
            IdentityError::Link(LoginLinkError::Used) => Self::LinkUsed,
            IdentityError::Link(LoginLinkError::Expired) => Self::LinkExpired,
            IdentityError::UnknownLink => Self::LinkUnknown,
            IdentityError::NoSession | IdentityError::AccessDenied(_) => Self::SessionEnded,
            IdentityError::NoPasskey | IdentityError::NoOwner => Self::NoPasskey,
            IdentityError::InvalidRecoveryCode => Self::RecoveryCodeInvalid,
            IdentityError::InvalidCredentials => Self::InvalidCredentials,
            IdentityError::InvalidOneTimeCode => Self::OneTimeCodeInvalid,
            IdentityError::Validation(ValidationError::WeakPassword { .. }) => Self::WeakPassword,
            IdentityError::Validation(
                ValidationError::InvalidEmail { .. } | ValidationError::InvalidPhoneNumber { .. },
            ) => Self::IdentifierInvalid,
            IdentityError::Delivery(DeliveryError::Unavailable(Channel::Phone)) => {
                Self::PhoneUnavailable
            }
            IdentityError::Delivery(DeliveryError::Unavailable(Channel::Email)) => {
                Self::EmailUnavailable
            }
            IdentityError::Delivery(DeliveryError::Failed(error)) => {
                tracing::error!(%error, "a sign-in code could not be sent");
                Self::DeliveryFailed
            }
            IdentityError::OwnerAlreadyExists => Self::AlreadySetUp,
            IdentityError::ProviderAccountTaken => Self::ProviderAccountTaken,
            IdentityError::EmailAlreadyUsed(_) => Self::ProfileInvalid,
            IdentityError::Provider(error) => {
                tracing::warn!(%error, "the identity provider did not change a password");
                Self::PasswordProviderAway
            }
            IdentityError::Ceremony(CeremonyError::Busy) => Self::Busy,
            IdentityError::Ceremony(error) => {
                tracing::warn!(%error, "a passkey exchange failed");
                Self::PasskeyFailed
            }
            error => {
                tracing::error!(?error, "an access use case failed");
                Self::Unexpected
            }
        }
    }
}

/// What the browser needs for a passkey: the exchange and its options.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ChallengeView {
    pub(crate) ceremony: String,
    pub(crate) options: String,
}

#[cfg(feature = "ssr")]
impl From<identity_application::ports::Challenge> for ChallengeView {
    fn from(challenge: identity_application::ports::Challenge) -> Self {
        Self {
            ceremony: challenge.ceremony.to_string(),
            options: challenge.options,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PasskeyView {
    pub(crate) name: String,
    pub(crate) created: Date,
    pub(crate) last_used: Option<Date>,
}

#[cfg(feature = "ssr")]
impl From<identity_application::PasskeyDto> for PasskeyView {
    fn from(passkey: identity_application::PasskeyDto) -> Self {
        Self {
            name: passkey.name,
            created: passkey.created_at.into(),
            last_used: passkey.last_used_at.map(Date::from),
        }
    }
}

/// What the account page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum AccountView {
    /// Nobody signed in: the page sends the visitor to sign in.
    Visitor,
    /// A sign-in link is being used: register the first passkey.
    Enrolling,
    SignedIn {
        is_owner: bool,
        has_password: bool,
        passkeys: Vec<PasskeyView>,
        unused_codes: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Locale;

    #[test]
    fn every_failure_has_a_message() {
        for failure in [
            AccessFailure::LinkUsed,
            AccessFailure::LinkExpired,
            AccessFailure::LinkUnknown,
            AccessFailure::SessionEnded,
            AccessFailure::NoPasskey,
            AccessFailure::PasskeyFailed,
            AccessFailure::Unsupported,
            AccessFailure::RecoveryCodeInvalid,
            AccessFailure::IdentifierInvalid,
            AccessFailure::InvalidCredentials,
            AccessFailure::OneTimeCodeInvalid,
            AccessFailure::PhoneUnavailable,
            AccessFailure::EmailUnavailable,
            AccessFailure::DeliveryFailed,
            AccessFailure::WeakPassword,
            AccessFailure::Busy,
            AccessFailure::Unexpected,
        ] {
            assert_ne!(failure.message(Locale::fr), "");
        }
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn a_refused_link_reads_back_its_reason() {
        for failure in [
            AccessFailure::LinkUsed,
            AccessFailure::LinkExpired,
            AccessFailure::LinkUnknown,
        ] {
            assert_eq!(
                AccessFailure::from_link_reason(failure.link_reason()),
                failure
            );
        }
        assert_eq!(
            AccessFailure::from_link_reason("forged"),
            AccessFailure::LinkUnknown
        );
    }
}

/// What the setup page sends: the owner's profile and password, as typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OwnerSetup {
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    pub(crate) job_title: String,
    pub(crate) birthdate: String,
    pub(crate) email: String,
    pub(crate) phone: String,
    pub(crate) country: String,
    pub(crate) city: String,
    pub(crate) password: String,
}

#[cfg(feature = "ssr")]
impl OwnerSetup {
    /// The profile, every field checked by its value object.
    pub(crate) fn profile(&self) -> Result<identity_domain::Profile, AccessFailure> {
        use identity_domain::value_objects::{Email, JobTitle, Location, PersonName};

        let invalid = |_| AccessFailure::ProfileInvalid;
        Ok(identity_domain::Profile {
            name: PersonName::new(&self.first_name, &self.last_name).map_err(invalid)?,
            job_title: JobTitle::new(&self.job_title).map_err(invalid)?,
            birthdate: self.birthdate.parse().map_err(invalid)?,
            email: Email::parse(&self.email).map_err(invalid)?,
            phone_number: self.phone.parse().map_err(invalid)?,
            location: Location::new(&self.country, &self.city).map_err(invalid)?,
        })
    }
}
