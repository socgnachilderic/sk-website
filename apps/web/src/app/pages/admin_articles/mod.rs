//! The owner's articles: the list, where each language stands, whether the
//! home page puts it forward, and a dialog that starts a new one and opens
//! it in the editor; and the topics they are filed under.

mod article_row;
mod article_table;
mod list_page;
mod new_form;
mod tabs;
mod topics;

pub(crate) use list_page::AdminArticlesPage;
pub(crate) use topics::AdminTopicsPage;

use crate::i18n::{Locale, td_string};

/// The name of a language of the site, in the reader's.
pub(in crate::app::pages) fn language_name(locale: Locale, code: &str) -> &'static str {
    match code {
        "en" => td_string!(locale, presentations.language_en),
        _ => td_string!(locale, presentations.language_fr),
    }
}
