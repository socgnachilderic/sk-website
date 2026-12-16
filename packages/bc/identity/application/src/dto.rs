use chrono::{DateTime, Utc};
use identity_domain::Account;
use identity_domain::access::Passkey;
use serde::{Deserialize, Serialize};
use sk_kernel::Language;

/// An account as exposed to the presentation layer: plain, serialisable data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountDto {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub job_title: String,
    pub birthdate: String,
    pub email: String,
    pub phone_number: String,
    pub country: String,
    pub city: String,
    pub is_owner: bool,
}

impl From<&Account> for AccountDto {
    fn from(account: &Account) -> Self {
        let profile = account.profile();
        Self {
            id: account.id().to_string(),
            first_name: profile.name.first_name().to_owned(),
            last_name: profile.name.last_name().to_owned(),
            job_title: profile.job_title.to_string(),
            birthdate: profile.birthdate.to_string(),
            email: profile.email.to_string(),
            phone_number: profile.phone_number.to_string(),
            country: profile.location.country().to_owned(),
            city: profile.location.city().to_owned(),
            is_owner: account.is_owner(),
        }
    }
}

/// A secret handed out once (a session for a cookie, a link for an address),
/// with the moment it stops working.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuedSecret {
    pub secret: String,
    pub expires_at: DateTime<Utc>,
}

/// Where a valid sign-in link leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkDestination {
    /// The account's language, for the page the link opens.
    pub language: Language,
}

/// What a passkey registration gives back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enrolment {
    /// A session, when the passkey was registered through a sign-in link.
    pub session: Option<IssuedSecret>,
    /// New recovery codes, printed once, when the account had none left.
    pub recovery_codes: Option<Vec<String>>,
}

/// A passkey as listed to its owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasskeyDto {
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

impl From<&Passkey> for PasskeyDto {
    fn from(passkey: &Passkey) -> Self {
        Self {
            name: passkey.name.as_str().to_owned(),
            created_at: passkey.created_at,
            last_used_at: passkey.last_used_at,
        }
    }
}

/// What the owner sees of their own access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessOverview {
    pub passkeys: Vec<PasskeyDto>,
    pub unused_recovery_codes: usize,
    pub has_password: bool,
}
