//! The YAML file listing the users to register.

use std::path::Path;

use anyhow::Context;
use identity_domain::value_objects::{Email, JobTitle, Location, PersonName};
use identity_domain::{PersonalDetails, Profile, ValidationError};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SeedFile {
    pub(crate) users: Vec<SeedUser>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SeedUser {
    first_name: String,
    last_name: String,
    email: String,
    phone_number: String,
    birthdate: String,
    country: String,
    city: String,
    jobs: String,
    #[serde(default)]
    pub(crate) is_superuser: bool,
}

impl SeedFile {
    pub(crate) fn read(path: &Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        serde_norway::from_str(&content)
            .with_context(|| format!("{} is not a valid seed file", path.display()))
    }
}

impl SeedUser {
    pub(crate) fn email(&self) -> &str {
        &self.email
    }
}

impl TryFrom<&SeedUser> for Profile {
    type Error = ValidationError;

    fn try_from(user: &SeedUser) -> Result<Self, Self::Error> {
        Ok(Self {
            name: PersonName::new(&user.first_name, &user.last_name)?,
            email: Email::parse(&user.email)?,
            phone_number: Some(user.phone_number.parse()?),
            details: Some(PersonalDetails {
                job_title: JobTitle::new(&user.jobs)?,
                birthdate: user.birthdate.parse()?,
                location: Location::new(&user.country, &user.city)?,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_file_is_valid() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sk-config-example.yaml");
        let file = SeedFile::read(&path).expect("example file parses");

        let profiles: Result<Vec<Profile>, _> = file.users.iter().map(Profile::try_from).collect();

        assert_eq!(profiles.map(|p| p.len()), Ok(2));
        assert_eq!(file.users.iter().filter(|u| u.is_superuser).count(), 1);
    }
}
