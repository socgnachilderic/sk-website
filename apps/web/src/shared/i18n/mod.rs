//! The two languages of the site: language negotiation, interface strings and
//! the Leptos context that tells every component which language to speak.

mod context;
mod dates;
mod lang;
mod messages;
#[cfg(any(feature = "ssr", test))]
mod negotiation;

pub(crate) use context::{LanguageScope, use_lang, use_messages};
pub(crate) use dates::Date;
pub(crate) use lang::Lang;
pub(crate) use messages::{ChapterMessages, Messages, fill};
