//! What the site adds to the [`Locale`] `leptos_i18n` generates: the order of
//! the language menu, its cookie and its names.

use crate::i18n::{I18nLocaleTrait, Locale};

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

    /// Open Graph locale of the pages written in this language.
    pub(crate) fn og_locale(self) -> &'static str {
        match self {
            Self::fr => "fr_FR",
            Self::en => "en_US",
        }
    }
}
