//! The two languages of the site. The strings live in `locales/<locale>/<namespace>.json`,
//! which `leptos_i18n` compiles into the `crate::i18n` module (`Locale`,
//! `use_i18n`, `I18nContextProvider`, `t!`, `td_string!`…); this module adds
//! what the site says about each language and the written dates. The language
//! of a page is the one its address names (`app::layout::LanguageShell`).

mod bilingual;
mod dates;
mod locale;
#[cfg(test)]
mod locales;
mod moment;

pub(crate) use bilingual::Bilingual;
pub(crate) use dates::{Date, days_in_month, month_name, weekday_name};
pub(crate) use moment::Moment;
