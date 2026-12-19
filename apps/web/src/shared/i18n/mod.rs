//! The two languages of the site. The strings live in `locales/<domain>/{en,fr}.json`,
//! which `leptos_i18n` compiles into the `crate::i18n` module (`Locale`,
//! `use_i18n`, `t!`, `td_string!`…); this module adds the language named in the
//! URL, the negotiation for addresses that name none, and the written dates.

mod context;
mod dates;
mod locale;
#[cfg(test)]
mod locales;
mod moment;
#[cfg(any(feature = "ssr", test))]
mod negotiation;

pub(crate) use context::LanguageScope;
pub(crate) use dates::{Date, days_in_month, month_name, weekday_name};
pub(crate) use moment::Moment;
