use identity_domain::{Role, User};
use serde::{Deserialize, Serialize};

/// A user as exposed to the presentation layer: plain, serialisable data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserDto {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub job_title: String,
    pub birthdate: String,
    pub email: String,
    pub phone_number: String,
    pub country: String,
    pub city: String,
    pub is_superuser: bool,
}

impl From<&User> for UserDto {
    fn from(user: &User) -> Self {
        let profile = user.profile();
        Self {
            id: user.id().to_string(),
            first_name: profile.name.first_name().to_owned(),
            last_name: profile.name.last_name().to_owned(),
            job_title: profile.job_title.to_string(),
            birthdate: profile.birthdate.to_string(),
            email: profile.email.to_string(),
            phone_number: profile.phone_number.to_string(),
            country: profile.location.country().to_owned(),
            city: profile.location.city().to_owned(),
            is_superuser: user.role() == Role::Superuser,
        }
    }
}
