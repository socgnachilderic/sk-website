//! What the workshop says of the owner's articles and workshops, where the
//! two differ.

use crate::features::blog::Form;
use crate::i18n::{Locale, td_string};

impl Form {
    /// The browser's tab.
    pub(crate) fn desk_title(self) -> fn(Locale, &str) -> String {
        match self {
            Self::Article => {
                |locale, name| td_string!(locale, writing.title, name = name).to_string()
            }
            Self::Workshop => {
                |locale, name| td_string!(locale, workshops.title, name = name).to_string()
            }
        }
    }

    pub(super) fn many(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, admin.sections.articles),
            Self::Workshop => td_string!(locale, filing.workshops_tab),
        }
    }

    pub(super) fn lead(self) -> fn(Locale) -> &'static str {
        match self {
            Self::Article => |locale| td_string!(locale, writing.lead),
            Self::Workshop => |locale| td_string!(locale, writing.workshops_lead),
        }
    }

    /// The button that starts one.
    pub(super) fn start(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, writing.new_article),
            Self::Workshop => td_string!(locale, writing.new_workshop),
        }
    }

    pub(super) fn none_written(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, writing.empty),
            Self::Workshop => td_string!(locale, writing.workshops_empty),
        }
    }

    pub(super) fn none_match(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, filing.none_match),
            Self::Workshop => td_string!(locale, filing.no_workshop_match),
        }
    }

    pub(super) fn counted(self, locale: Locale, count: usize) -> String {
        match self {
            Self::Article => td_string!(locale, filing.total, count = count).to_string(),
            Self::Workshop => td_string!(locale, filing.workshops_total, count = count).to_string(),
        }
    }
}
