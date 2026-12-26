//! The books of the reading notebook, in the order readers find them, each
//! with the quote kept from it.

mod entry;

use leptos::prelude::*;
use leptos_icons::Icon;

use self::entry::fields;
use super::entry::{Entries, EntryPanel, EntrySection, EntryTable};
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Page;
use crate::features::library::{BookEntry, list_owner_books, list_owner_quotes};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

const COLUMNS: &[fn(Locale) -> &'static str] = &[
    |locale| td_string!(locale, library.book),
    |locale| td_string!(locale, library.author),
    |locale| td_string!(locale, library.finished),
];

/// `/{lang}/admin/reading`.
#[component]
pub(crate) fn AdminReadingPage() -> impl IntoView {
    let i18n = use_i18n();
    let books = Resource::new(|| (), |()| list_owner_books());
    // The passages to choose from: only the panel, in the browser, reads
    // them.
    let quotes = LocalResource::new(list_owner_quotes);
    let passages = RwSignal::new(Vec::new());
    Effect::new(move |_| {
        if let Some(Ok(quotes)) = quotes.get() {
            passages.set(quotes);
        }
    });
    let entries = Entries::new(Callback::new(move |()| books.refetch()));
    let cells = Callback::new(move |book: BookEntry| {
        let finished = book.finished.clone();
        let book = StoredValue::new(book);
        view! {
            <td class="lead">
                <span class="t-title">
                    {move || book.with_value(|book| book.texts.get(i18n.get_locale()).title.clone())}
                </span>
            </td>
            <td>{move || book.with_value(|book| book.texts.get(i18n.get_locale()).author.clone())}</td>
            <td><span class="t-mono">{finished}</span></td>
        }
        .into_any()
    });
    let draw = Callback::new(move |books: Vec<BookEntry>| {
        view! {
            <EntryTable
                entries
                rows=books
                columns=COLUMNS
                cells
                ordered=true
                empty=[
                    |locale| td_string!(locale, admin.sections.reading),
                    |locale| td_string!(locale, library.books_empty),
                ]
            />
        }
        .into_any()
    });

    view! {
        <Workshop
            section=Section::Reading
            title=|locale, name| td_string!(locale, library.books_title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.reading).to_owned())
                lead=|locale| td_string!(locale, library.books_lead)
            >
                <a class="btn btn-line" href=move || Page::Reading.path(i18n.get_locale())>
                    {move || t_string!(i18n, entry.view)}
                </a>
                <button class="btn" type="button" aria-haspopup="dialog" on:click=move |_| entries.edit(BookEntry::default())>
                    <Icon icon=icondata_lu::LuPlus />
                    {move || t_string!(i18n, library.new_book)}
                </button>
            </PageHead>
            <EntryPanel entries id="book-panel" fields=Callback::new(move |form| fields(form, passages)) />
            <EntrySection list=books draw />
        </Workshop>
    }
}
