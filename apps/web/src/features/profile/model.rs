use serde::{Deserialize, Serialize};

use crate::i18n::Locale;

/// What every visitor may know about the owner: the name and the job title.
///
/// The view model is serialised into the page for hydration, so it must never
/// carry contact details: those are reserved for recruiters and clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OwnerIdentity {
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    /// The title the account was registered with, in one language.
    pub(crate) job_title: String,
    /// `(language code, title)` from the résumé's profile, once imported.
    pub(crate) titles: Vec<(String, String)>,
}

impl OwnerIdentity {
    /// `LAST NAME First name`, the usual order in French-speaking Cameroon.
    pub(crate) fn full_name(&self) -> String {
        format!("{} {}", self.last_name.to_uppercase(), self.first_name)
    }

    /// The job title in `locale`: the résumé's, else the account's.
    pub(crate) fn title(&self, locale: Locale) -> &str {
        self.titles
            .iter()
            .find(|(code, _)| code == locale.code())
            .map_or(&self.job_title, |(_, title)| title)
    }
}

#[cfg(feature = "ssr")]
impl OwnerIdentity {
    pub(crate) fn new(
        user: identity_application::AccountDto,
        profile: Vec<resume_application::catalogue::ProfileTextDto>,
    ) -> Self {
        Self {
            first_name: user.first_name,
            last_name: user.last_name,
            job_title: user.job_title.unwrap_or_default(),
            titles: profile
                .into_iter()
                .map(|text| (text.language.code().to_owned(), text.title))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owner(titles: Vec<(String, String)>) -> OwnerIdentity {
        OwnerIdentity {
            first_name: "Childéric".into(),
            last_name: "Socgna Kouyem".into(),
            job_title: "Ingénieur logiciel".into(),
            titles,
        }
    }

    #[test]
    fn full_name_puts_the_last_name_first_in_capitals() {
        assert_eq!(owner(vec![]).full_name(), "SOCGNA KOUYEM Childéric");
    }

    #[test]
    fn the_resume_title_comes_first_and_the_account_title_after() {
        let owner = owner(vec![("en".into(), "Software engineer".into())]);

        assert_eq!(owner.title(Locale::en), "Software engineer");
        assert_eq!(owner.title(Locale::fr), "Ingénieur logiciel");
    }
}
