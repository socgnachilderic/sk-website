//! `/{lang}/admin/journal`: who changed what, and when, the latest first.
//! The journal is written by the server as each change succeeds; this page
//! only reads it.

mod table;
mod words;

use leptos::prelude::*;

use self::table::JournalTable;
use crate::app::layout::{Section, Workshop};
use crate::app::pages::lists::ListAddress;
use crate::features::journal::{JOURNAL, read_journal};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

#[component]
pub(crate) fn AdminJournalPage() -> impl IntoView {
    let i18n = use_i18n();
    let address = ListAddress::new(JOURNAL);
    let lines = Resource::new(move || address.query.get(), read_journal);

    view! {
        <Workshop
            section=Section::Journal
            title=|locale, name| td_string!(locale, journal.title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.journal).to_owned())
                lead=|locale| td_string!(locale, journal.lead)
            />
            <JournalTable lines address />
        </Workshop>
    }
}
