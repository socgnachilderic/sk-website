//! The library of quotes, and the one each step of the home page's journey
//! shows. The steps are the code's; the owner chooses what they say.

mod entry;
mod journey;

use leptos::prelude::*;
use leptos_icons::Icon;

use self::entry::fields;
use self::journey::Journey;
use super::entry::{Entries, EntryPanel, EntrySection, EntryTable, Managed};
use crate::app::layout::{Section, Workshop};
use crate::features::library::{QuoteEntry, list_owner_quotes};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

const COLUMNS: &[fn(Locale) -> &'static str] = &[
    |locale| td_string!(locale, library.quote),
    |locale| td_string!(locale, library.author),
    |locale| td_string!(locale, library.steps),
];

/// `/{lang}/admin/quotes`.
#[component]
pub(crate) fn AdminQuotesPage() -> impl IntoView {
    let i18n = use_i18n();
    let quotes = Resource::new(|| (), |()| list_owner_quotes());
    let changed = Callback::new(move |()| quotes.refetch());
    let entries = Entries::new(changed);
    let cells = Callback::new(move |quote: QuoteEntry| {
        let quote = StoredValue::new(quote);
        view! {
            <td class="lead">
                <span class="t-title">
                    {move || quote.with_value(|quote| excerpt(&quote.texts.get(i18n.get_locale()).text, 90))}
                </span>
            </td>
            <td>{move || quote.with_value(|quote| quote.name(i18n.get_locale()))}</td>
            <td><span class="t-mono">{quote.with_value(|quote| quote.steps.len())}</span></td>
        }
        .into_any()
    });
    let draw = Callback::new(move |quotes: Vec<QuoteEntry>| {
        view! {
            <EntryTable
                entries
                rows=quotes
                columns=COLUMNS
                cells
                empty=[
                    |locale| td_string!(locale, admin.sections.epigraphs),
                    |locale| td_string!(locale, library.quotes_empty),
                ]
            />
        }
        .into_any()
    });

    view! {
        <Workshop
            section=Section::Epigraphs
            title=|locale, name| td_string!(locale, library.quotes_title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.epigraphs).to_owned())
                lead=|locale| td_string!(locale, library.quotes_lead)
            >
                <button class="btn" type="button" aria-haspopup="dialog" on:click=move |_| entries.edit(QuoteEntry::default())>
                    <Icon icon=icondata_lu::LuPlus />
                    {move || t_string!(i18n, library.new_quote)}
                </button>
            </PageHead>
            <EntryPanel entries id="quote-panel" fields=Callback::new(fields) />
            <Journey quotes changed />
            <EntrySection list=quotes draw />
        </Workshop>
    }
}

/// The first `most` characters of a text.
pub(super) fn excerpt(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }

    let cut: String = text.chars().take(most).collect();
    format!("{}…", cut.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_quote_is_cut() {
        assert_eq!(excerpt("Simplicité", 10), "Simplicité");
        assert_eq!(excerpt("Un deux trois", 8), "Un deux…");
    }
}
