//! What the pages say of an article and of a workshop, where the two differ.

use crate::features::blog::Form;
use crate::i18n::{Locale, td_string};

impl Form {
    pub(super) fn list_title(self, locale: Locale, name: &str) -> String {
        match self {
            Self::Article => td_string!(locale, blog.title, name = name).to_string(),
            Self::Workshop => td_string!(locale, workshops.title, name = name).to_string(),
        }
    }

    pub(super) fn kicker(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, blog.kicker),
            Self::Workshop => td_string!(locale, workshops.kicker),
        }
    }

    /// What one of them is: « Article ». Its PDF says it.
    #[cfg(feature = "ssr")]
    pub(crate) fn one(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, blog.one),
            Self::Workshop => td_string!(locale, workshops.one),
        }
    }

    pub(super) fn heading(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, blog.heading),
            Self::Workshop => td_string!(locale, workshops.heading),
        }
    }

    pub(super) fn lede(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, blog.lede),
            Self::Workshop => td_string!(locale, workshops.lede),
        }
    }

    pub(super) fn shown(self, locale: Locale, count: usize) -> String {
        match self {
            Self::Article => td_string!(locale, blog.shown, count = count).to_string(),
            Self::Workshop => td_string!(locale, workshops.shown, count = count).to_string(),
        }
    }

    pub(super) fn filter_label(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, blog.filter_label),
            Self::Workshop => td_string!(locale, workshops.filter_label),
        }
    }

    pub(super) fn empty_heading(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, blog.empty_heading),
            Self::Workshop => td_string!(locale, workshops.empty_heading),
        }
    }

    pub(super) fn empty_body(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, blog.empty_body),
            Self::Workshop => td_string!(locale, workshops.empty_body),
        }
    }

    pub(super) fn none_yet(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, blog.none_yet),
            Self::Workshop => td_string!(locale, workshops.none_yet),
        }
    }

    pub(super) fn unavailable(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, blog.unavailable),
            Self::Workshop => td_string!(locale, workshops.unavailable),
        }
    }

    /// The link back to the list, from one of its writings or its editor.
    pub(crate) fn all(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, article.back),
            Self::Workshop => td_string!(locale, workshops.back),
        }
    }

    pub(super) fn untranslated_title(self, locale: Locale, name: &str) -> String {
        match self {
            Self::Article => {
                td_string!(locale, article.untranslated_title, name = name).to_string()
            }
            Self::Workshop => {
                td_string!(locale, workshops.untranslated_title, name = name).to_string()
            }
        }
    }

    pub(super) fn untranslated_heading(self, locale: Locale) -> &'static str {
        match self {
            Self::Article => td_string!(locale, article.untranslated_heading),
            Self::Workshop => td_string!(locale, workshops.untranslated_heading),
        }
    }
}
