//! The owner's presentations: the list (`/{lang}/admin/presentations`),
//! where one is started, copied or removed, and the editor of one
//! (`/{lang}/admin/presentations/{id}`). Anyone else is sent to the sign-in
//! page by the server.

mod editor;
mod list_page;
mod list_state;
mod new_form;
mod presentation_row;
mod presentation_table;
mod row_actions;

pub(crate) use editor::PresentationEditorPage;
pub(crate) use list_page::PresentationsPage;

use crate::i18n::{Locale, td_string};

/// The name of a language a presentation is written in, by its code.
fn language_name(locale: Locale, code: &str) -> &'static str {
    match code {
        "en" => td_string!(locale, presentations.language_en),
        _ => td_string!(locale, presentations.language_fr),
    }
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
