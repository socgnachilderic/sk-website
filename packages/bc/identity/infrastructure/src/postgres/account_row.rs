use chrono::NaiveDate;
use identity_domain::value_objects::{
    AccountId, Birthdate, Email, JobTitle, Location, PersonName, PhoneNumber,
};
use identity_domain::{Account, Profile, ValidationError};
use sk_kernel::{Grant, Language, RepositoryError};
use uuid::Uuid;

/// A row of the `accounts` table, with the names of its grants.
#[derive(Debug, sqlx::FromRow)]
pub(super) struct AccountRow {
    pub(super) account_id: Uuid,
    pub(super) first_name: String,
    pub(super) last_name: String,
    pub(super) jobs: String,
    pub(super) birthdate: NaiveDate,
    pub(super) email: Option<String>,
    pub(super) phone_number: Option<String>,
    pub(super) country: String,
    pub(super) city: String,
    pub(super) language: String,
    pub(super) grants: Vec<String>,
}

impl TryFrom<AccountRow> for Account {
    type Error = RepositoryError;

    fn try_from(row: AccountRow) -> Result<Self, Self::Error> {
        let id = row.account_id;
        let corrupted = |error: &dyn std::fmt::Display| {
            RepositoryError::CorruptedRecord(format!("account {id}: {error}"))
        };
        let invalid = |error: ValidationError| corrupted(&error);
        let missing = |column: &str| corrupted(&format!("`{column}` is null"));

        let email = row.email.as_deref().ok_or_else(|| missing("email"))?;
        let phone_number = row
            .phone_number
            .as_deref()
            .ok_or_else(|| missing("phone_number"))?;

        let profile = Profile {
            name: PersonName::new(&row.first_name, &row.last_name).map_err(invalid)?,
            job_title: JobTitle::new(&row.jobs).map_err(invalid)?,
            birthdate: Birthdate::new(row.birthdate),
            email: Email::parse(email).map_err(invalid)?,
            phone_number: phone_number.parse::<PhoneNumber>().map_err(invalid)?,
            location: Location::new(&row.country, &row.city).map_err(invalid)?,
        };
        let language = row
            .language
            .parse::<Language>()
            .map_err(|error| corrupted(&error))?;
        let grants = row
            .grants
            .iter()
            .map(|grant| grant.parse::<Grant>().map_err(|error| corrupted(&error)))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Account::restore(
            AccountId::from_uuid(id),
            profile,
            language,
            grants,
        ))
    }
}
