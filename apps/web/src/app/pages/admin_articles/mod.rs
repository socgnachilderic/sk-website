//! The owner's articles: the list, where each language stands, and a dialog
//! that starts a new one and opens it in the editor.

mod list_page;
mod new_form;

pub(crate) use list_page::AdminArticlesPage;

use crate::i18n::{Locale, td_string};

/// The name of a language of the site, in the reader's.
pub(in crate::app::pages) fn language_name(locale: Locale, code: &str) -> &'static str {
    match code {
        "en" => td_string!(locale, presentations.language_en),
        _ => td_string!(locale, presentations.language_fr),
    }
}
