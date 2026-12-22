use leptos::prelude::*;

use super::entry::Entry;
use crate::features::resume::EntryView;
use crate::i18n::{Locale, td_string, use_i18n};

/// The kinds of entries, in the order of the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Heading {
    Experiences,
    Education,
    Certifications,
}

impl Heading {
    fn id(self) -> &'static str {
        match self {
            Self::Experiences => "experiences",
            Self::Education => "education",
            Self::Certifications => "certifications",
        }
    }

    fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Experiences => td_string!(locale, resume.experiences),
            Self::Education => td_string!(locale, resume.education),
            Self::Certifications => td_string!(locale, resume.certifications),
        }
    }
}

/// A section of entries, left out when it has none.
#[component]
pub(super) fn EntryList(heading: Heading, entries: Vec<EntryView>) -> impl IntoView {
    let i18n = use_i18n();
    (!entries.is_empty()).then(|| {
        view! {
            <section class="resume-section" id=heading.id() aria-labelledby=format!("{}-title", heading.id())>
                <h2 id=format!("{}-title", heading.id())>{move || heading.label(i18n.get_locale())}</h2>
                <ol class="resume-entries">
                    {entries.into_iter().map(|entry| view! { <Entry entry /> }).collect_view()}
                </ol>
            </section>
        }
    })
}
