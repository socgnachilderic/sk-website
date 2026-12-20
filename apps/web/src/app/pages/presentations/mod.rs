//! The owner's presentations: the list (`/{lang}/admin/presentations`),
//! where one is started, copied or removed, and the editor of one
//! (`/{lang}/admin/presentations/{id}`). Anyone else is sent to the sign-in
//! page by the server.

mod bulk_delete;
mod editor;
mod list_page;
mod list_state;
mod new_form;
mod presentation_row;
mod presentation_table;
mod row_actions;

pub(crate) use editor::PresentationEditorPage;
pub(crate) use list_page::PresentationsPage;

use leptos::prelude::*;
use leptos_i18n::I18nContext;

use crate::i18n::{Locale, td_string};
use crate::shared::components::Options;

/// The name of a language a presentation is written in, by its code.
fn language_name(locale: Locale, code: &str) -> &'static str {
    match code {
        "en" => td_string!(locale, presentations.language_en),
        _ => td_string!(locale, presentations.language_fr),
    }
}

/// The languages a presentation may be written in, named in the reader's.
fn languages(i18n: I18nContext<Locale>) -> Options {
    Signal::derive(move || {
        let locale = i18n.get_locale();
        ["fr", "en"]
            .map(|code| (code.to_owned(), language_name(locale, code).to_owned()))
            .to_vec()
    })
}

/// The heading of a kind of subject: `experience`… or `project`.
fn kind_label(locale: Locale, kind: &str) -> &'static str {
    match kind {
        "experience" => td_string!(locale, presentations.kind.experience),
        "education" => td_string!(locale, presentations.kind.education),
        "skill" => td_string!(locale, presentations.kind.skill),
        "certification" => td_string!(locale, presentations.kind.certification),
        _ => td_string!(locale, presentations.kind.project),
    }
}
