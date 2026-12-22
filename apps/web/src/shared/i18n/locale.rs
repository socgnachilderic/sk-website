//! What the site adds to the [`Locale`] `leptos_i18n` generates: the order of
//! the language menu, its cookie and its names.

use leptos::prelude::*;
use leptos_i18n::I18nContext;

use crate::i18n::{I18nLocaleTrait, Locale, td_string};
use crate::shared::components::Options;

/// Every public page exists in both languages. The language of visitors whose
/// browser asks for neither French nor English is the default one, English:
/// recruiters read English everywhere.
impl Locale {
    /// In the order of the language menu.
    pub(crate) const ALL: [Self; 2] = [Self::fr, Self::en];

    /// Name of the cookie in which the `leptos_i18n` context remembers the
    /// language of the last page read, so that `/` opens the site in it.
    pub(crate) const COOKIE: &str = "lang";

    /// The cookie's attributes: the whole site, a year, never sent by another
    /// site's request.
    pub(crate) fn cookie_options() -> leptos_i18n::context::CookieOptions<Self> {
        const ONE_YEAR_MS: i64 = 365 * 24 * 60 * 60 * 1000;
        leptos_i18n::context::CookieOptions::default()
            .path("/")
            .max_age(ONE_YEAR_MS)
            .same_site(leptos_use::SameSite::Lax)
    }

    /// ISO 639-1 code, used in URLs and in the `lang` attribute.
    pub(crate) fn code(self) -> &'static str {
        I18nLocaleTrait::as_str(self)
    }

    /// The language named in its own language, as the language menu shows it.
    pub(crate) fn native_name(self) -> &'static str {
        match self {
            Self::fr => "Français",
            Self::en => "English",
        }
    }

    /// The language named in the reader's, as a choice or a label shows it.
    pub(crate) fn named_in(self, reader: Self) -> &'static str {
        match self {
            Self::fr => td_string!(reader, presentations.language_fr),
            Self::en => td_string!(reader, presentations.language_en),
        }
    }

    /// The languages to choose from (their codes), named in the reader's.
    pub(crate) fn choices(i18n: I18nContext<Self>) -> Options {
        Signal::derive(move || {
            let reader = i18n.get_locale();
            Self::ALL
                .map(|lang| (lang.code().to_owned(), lang.named_in(reader).to_owned()))
                .to_vec()
        })
    }

    /// Open Graph locale of the pages written in this language.
    pub(crate) fn og_locale(self) -> &'static str {
        match self {
            Self::fr => "fr_FR",
            Self::en => "en_US",
        }
    }
}

/// The site's languages are the languages the contexts store content in.
impl From<Locale> for sk_kernel::Language {
    fn from(locale: Locale) -> Self {
        match locale {
            Locale::fr => Self::French,
            Locale::en => Self::English,
        }
    }
}

impl From<sk_kernel::Language> for Locale {
    fn from(language: sk_kernel::Language) -> Self {
        match language {
            sk_kernel::Language::French => Self::fr,
            sk_kernel::Language::English => Self::en,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_language_of_the_site_is_a_stored_language() {
        for locale in Locale::ALL {
            let language = sk_kernel::Language::from(locale);
            assert_eq!(language.code(), locale.code());
            assert_eq!(Locale::from(language), locale);
        }
    }
}
