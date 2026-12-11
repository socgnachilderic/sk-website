use chrono::NaiveDate;
use identity_domain::value_objects::{
    Birthdate, Email, JobTitle, Location, PersonName, PhoneNumber, UserId,
};
use identity_domain::{Role, User, UserProfile, ValidationError};
use sk_kernel::RepositoryError;
use uuid::Uuid;

/// A row of the `users` table, as stored.
#[derive(Debug, sqlx::FromRow)]
pub(super) struct UserRow {
    pub(super) user_id: Uuid,
    pub(super) first_name: String,
    pub(super) last_name: String,
    pub(super) jobs: String,
    pub(super) birthdate: NaiveDate,
    pub(super) email: Option<String>,
    pub(super) phone_number: Option<String>,
    pub(super) country: String,
    pub(super) city: String,
    pub(super) is_superuser: bool,
}

impl TryFrom<UserRow> for User {
    type Error = RepositoryError;

    fn try_from(row: UserRow) -> Result<Self, Self::Error> {
        let corrupted = |error: ValidationError| {
            RepositoryError::CorruptedRecord(format!("user {}: {error}", row.user_id))
        };
        let missing = |column: &str| {
            RepositoryError::CorruptedRecord(format!("user {}: `{column}` is null", row.user_id))
        };

        let email = row.email.as_deref().ok_or_else(|| missing("email"))?;
        let phone_number = row
            .phone_number
            .as_deref()
            .ok_or_else(|| missing("phone_number"))?;

        let profile = UserProfile {
            name: PersonName::new(&row.first_name, &row.last_name).map_err(corrupted)?,
            job_title: JobTitle::new(&row.jobs).map_err(corrupted)?,
            birthdate: Birthdate::new(row.birthdate),
            email: Email::parse(email).map_err(corrupted)?,
            phone_number: phone_number.parse::<PhoneNumber>().map_err(corrupted)?,
            location: Location::new(&row.country, &row.city).map_err(corrupted)?,
        };
        let role = if row.is_superuser {
            Role::Superuser
        } else {
            Role::Member
        };

        Ok(User::restore(UserId::from_uuid(row.user_id), profile, role))
    }
}
