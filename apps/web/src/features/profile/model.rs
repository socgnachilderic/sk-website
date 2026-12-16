use serde::{Deserialize, Serialize};

/// What every visitor may know about the owner: the name, nothing else.
///
/// The view model is serialised into the page for hydration, so it must never
/// carry contact details: those are reserved for recruiters and clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OwnerIdentity {
    pub(crate) first_name: String,
    pub(crate) last_name: String,
}

impl OwnerIdentity {
    /// `LAST NAME First name`, the usual order in French-speaking Cameroon.
    pub(crate) fn full_name(&self) -> String {
        format!("{} {}", self.last_name.to_uppercase(), self.first_name)
    }
}

#[cfg(feature = "ssr")]
impl From<identity_application::AccountDto> for OwnerIdentity {
    fn from(user: identity_application::AccountDto) -> Self {
        Self {
            first_name: user.first_name,
            last_name: user.last_name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_name_puts_the_last_name_first_in_capitals() {
        let owner = OwnerIdentity {
            first_name: "Childéric".into(),
            last_name: "Socgna Kouyem".into(),
        };
        assert_eq!(owner.full_name(), "SOCGNA KOUYEM Childéric");
    }
}
