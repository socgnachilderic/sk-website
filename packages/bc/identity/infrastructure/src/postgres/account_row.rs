use chrono::NaiveDate;
use identity_domain::value_objects::{
    AccountId, Birthdate, DisplayName, Email, JobTitle, Location, PersonName, PhoneNumber,
};
use identity_domain::{Account, PersonalDetails, Profile, ValidationError};
use sk_kernel::{Grant, Language, RepositoryError};
use uuid::Uuid;

/// A row of the `accounts` table, with the names of its grants.
#[derive(Debug, sqlx::FromRow)]
pub(super) struct AccountRow {
    pub(super) account_id: Uuid,
    pub(super) first_name: String,
    pub(super) last_name: String,
    pub(super) jobs: Option<String>,
    pub(super) birthdate: Option<NaiveDate>,
    pub(super) email: Option<String>,
    pub(super) phone_number: Option<String>,
    pub(super) country: Option<String>,
    pub(super) city: Option<String>,
    pub(super) language: String,
    pub(super) display_name: Option<String>,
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

        let details = match (row.jobs, row.birthdate, row.country, row.city) {
            (Some(jobs), Some(birthdate), Some(country), Some(city)) => Some(PersonalDetails {
                job_title: JobTitle::new(&jobs).map_err(invalid)?,
                birthdate: Birthdate::new(birthdate),
                location: Location::new(&country, &city).map_err(invalid)?,
            }),
            (None, None, None, None) => None,
            _ => return Err(missing("part of the personal details")),
        };

        let profile = Profile {
            name: PersonName::new(&row.first_name, &row.last_name).map_err(invalid)?,
            email: Email::parse(email).map_err(invalid)?,
            phone_number: row
                .phone_number
                .as_deref()
                .map(str::parse::<PhoneNumber>)
                .transpose()
                .map_err(invalid)?,
            details,
        };
        let display_name = row
            .display_name
            .as_deref()
            .map(DisplayName::new)
            .transpose()
            .map_err(invalid)?;
        let language = row
            .language
            .parse::<Language>()
            .map_err(|error| corrupted(&error))?;
        let grants = row
            .grants
            .iter()
            .map(|grant| grant.parse::<Grant>().map_err(|error| corrupted(&error)))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(
            Account::restore(AccountId::from_uuid(id), profile, language, grants)
                .appearing_as(display_name),
        )
    }
}
