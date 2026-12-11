use serde::{Deserialize, Serialize};

/// The owner profile as displayed: sent from the server to the browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OwnerProfile {
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    pub(crate) job_title: String,
    pub(crate) birthdate: String,
    pub(crate) email: String,
    pub(crate) phone_number: String,
    pub(crate) country: String,
    pub(crate) city: String,
}

impl OwnerProfile {
    /// `LAST NAME First name`, the usual order in French-speaking Cameroon.
    pub(crate) fn full_name(&self) -> String {
        format!("{} {}", self.last_name.to_uppercase(), self.first_name)
    }

    pub(crate) fn location(&self) -> String {
        format!("{}, {}", self.country, self.city)
    }
}

#[cfg(feature = "ssr")]
impl From<identity_application::UserDto> for OwnerProfile {
    fn from(user: identity_application::UserDto) -> Self {
        Self {
            first_name: user.first_name,
            last_name: user.last_name,
            job_title: user.job_title,
            birthdate: user.birthdate,
            email: user.email,
            phone_number: user.phone_number,
            country: user.country,
            city: user.city,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> OwnerProfile {
        OwnerProfile {
            first_name: "Childéric".into(),
            last_name: "Socgna".into(),
            job_title: "Developer".into(),
            birthdate: "1990-01-01".into(),
            email: "owner@example.com".into(),
            phone_number: "+237 690000000".into(),
            country: "Cameroun".into(),
            city: "Yaoundé".into(),
        }
    }

    #[test]
    fn full_name_puts_the_last_name_first_in_capitals() {
        assert_eq!(profile().full_name(), "SOCGNA Childéric");
    }

    #[test]
    fn location_reads_country_then_city() {
        assert_eq!(profile().location(), "Cameroun, Yaoundé");
    }
}
