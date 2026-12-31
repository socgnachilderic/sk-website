use serde::{Deserialize, Serialize};

use crate::app::routes::Page;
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
    TooManyAttempts,
    PhoneUnavailable,
    EmailUnavailable,
    DeliveryFailed,
    WeakPassword,
    PasswordProviderAway,
    Invalid(SetupField),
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
            Self::TooManyAttempts => td_string!(locale, sign_in.errors.too_many_attempts),
            Self::PhoneUnavailable => td_string!(locale, sign_in.errors.phone_unavailable),
            Self::EmailUnavailable => td_string!(locale, sign_in.errors.email_unavailable),
            Self::DeliveryFailed => td_string!(locale, sign_in.errors.delivery_failed),
            Self::WeakPassword => td_string!(locale, sign_in.errors.weak_password),
            Self::PasswordProviderAway => {
                td_string!(locale, sign_in.errors.password_provider_away)
            }
            Self::Invalid(field) => field.problem(locale),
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
            IdentityError::TooManyAttempts { .. } => Self::TooManyAttempts,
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
            IdentityError::EmailAlreadyUsed(_) => Self::Invalid(SetupField::Email),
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
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) created: Date,
    pub(crate) last_used: Option<Date>,
}

#[cfg(feature = "ssr")]
impl From<identity_application::PasskeyDto> for PasskeyView {
    fn from(passkey: identity_application::PasskeyDto) -> Self {
        Self {
            id: passkey.id.to_string(),
            name: passkey.name,
            created: passkey.created_at.into(),
            last_used: passkey.last_used_at.map(Date::from),
        }
    }
}

/// Who opens the owner's workshop, and where the others belong.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum DeskAccess {
    /// The owner: the workshop opens.
    Owner,
    /// Signed in without the owner's right.
    Elsewhere,
    /// Nobody signed in.
    Visitor,
}

#[cfg(feature = "ssr")]
impl From<&sk_kernel::Actor> for DeskAccess {
    fn from(actor: &sk_kernel::Actor) -> Self {
        match actor {
            sk_kernel::Actor::Visitor => Self::Visitor,
            actor if actor.holds(sk_kernel::Grant::Owner) => Self::Owner,
            sk_kernel::Actor::Account { .. } => Self::Elsewhere,
        }
    }
}

impl DeskAccess {
    /// Where each one's own part of the site starts.
    pub(crate) fn page(self) -> Page {
        match self {
            Self::Owner => Page::Admin,
            Self::Elsewhere => Page::Account,
            Self::Visitor => Page::SignIn,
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
        /// Whether a client space is theirs to enter.
        is_client: bool,
        has_password: bool,
        passkeys: Vec<PasskeyView>,
        unused_codes: usize,
    },
}

/// A field of the setup sheet, to say which one is wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SetupField {
    FirstName,
    LastName,
    JobTitle,
    Birthdate,
    Email,
    Phone,
    Country,
    City,
    Password,
}

impl SetupField {
    /// What is wrong with it, in `locale`.
    pub(crate) fn problem(self, locale: Locale) -> &'static str {
        match self {
            Self::FirstName => td_string!(locale, setup.invalid.first_name),
            Self::LastName => td_string!(locale, setup.invalid.last_name),
            Self::JobTitle => td_string!(locale, setup.invalid.job_title),
            Self::Birthdate => td_string!(locale, setup.invalid.birthdate),
            Self::Email => td_string!(locale, setup.invalid.email),
            Self::Phone => td_string!(locale, setup.invalid.phone),
            Self::Country => td_string!(locale, setup.invalid.country),
            Self::City => td_string!(locale, setup.invalid.city),
            Self::Password => td_string!(locale, sign_in.errors.weak_password),
        }
    }
}

/// What the setup page sends: the owner's profile and password. The places
/// are picked, not typed: a country code and a city's id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OwnerSetup {
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    pub(crate) job_title: String,
    /// `YYYY-MM-DD`.
    pub(crate) birthdate: String,
    pub(crate) email: String,
    /// The country the phone number is dialled in (ISO 3166-1 alpha-2).
    pub(crate) phone_region: String,
    /// The number as typed, without its dial code.
    pub(crate) phone: String,
    pub(crate) country: String,
    pub(crate) city: u32,
    pub(crate) password: String,
}

#[cfg(feature = "ssr")]
impl OwnerSetup {
    /// Every field the profile can check by itself, the first one wrong
    /// named.
    pub(crate) fn check(&self, today: chrono::NaiveDate) -> Result<CheckedOwner, AccessFailure> {
        use identity_domain::value_objects::{Birthdate, Email, JobTitle, PersonName, PhoneNumber};

        let invalid = |field| move |_| AccessFailure::Invalid(field);
        PersonName::new(&self.first_name, "-").map_err(invalid(SetupField::FirstName))?;
        let name = PersonName::new(&self.first_name, &self.last_name)
            .map_err(invalid(SetupField::LastName))?;
        let job_title = JobTitle::new(&self.job_title).map_err(invalid(SetupField::JobTitle))?;
        let birthdate: Birthdate = self
            .birthdate
            .parse()
            .map_err(invalid(SetupField::Birthdate))?;

        if birthdate.date() >= today {
            return Err(AccessFailure::Invalid(SetupField::Birthdate));
        }

        let email = Email::parse(&self.email).map_err(invalid(SetupField::Email))?;
        let phone_number = PhoneNumber::in_region(&self.phone_region, &self.phone)
            .map_err(invalid(SetupField::Phone))?;
        Ok(CheckedOwner {
            name,
            job_title,
            birthdate,
            email,
            phone_number,
        })
    }
}

/// The parts of the owner's profile checked by [`OwnerSetup::check`]; the
/// place is resolved apart.
#[cfg(feature = "ssr")]
pub(crate) struct CheckedOwner {
    pub(crate) name: identity_domain::value_objects::PersonName,
    pub(crate) job_title: identity_domain::value_objects::JobTitle,
    pub(crate) birthdate: identity_domain::value_objects::Birthdate,
    pub(crate) email: identity_domain::value_objects::Email,
    pub(crate) phone_number: identity_domain::value_objects::PhoneNumber,
}

/// A phone number as it is being typed: laid out the way its country writes
/// numbers, and whether it can be dialled yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PhoneShape {
    pub(crate) shown: String,
    pub(crate) valid: bool,
    /// A number of that country, to show the shape asked for.
    pub(crate) example: Option<String>,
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
            AccessFailure::TooManyAttempts,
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
