use leptos::prelude::*;

use crate::app::pages::admin_quotes::excerpt;
use crate::app::pages::entry::{Entry, EntryChoice, EntryField, Form, LanguageSwitch, Managed, at};
use crate::features::library::{BookEntry, QuoteEntry, Way, move_book, remove_book, save_book};
use crate::i18n::{Locale, td_string, use_i18n};
use crate::shared::error::AppError;

impl Managed for BookEntry {
    fn id(&self) -> Option<&str> {
        self.slug.as_deref()
    }

    fn name(&self, locale: Locale) -> String {
        self.texts.get(locale).title.clone()
    }

    fn heading(&self, locale: Locale) -> &'static str {
        if self.slug.is_none() {
            td_string!(locale, library.new_book)
        } else {
            td_string!(locale, library.edit_book)
        }
    }

    fn missing(&self) -> Option<Locale> {
        self.texts
            .missing(|text| !text.title.trim().is_empty() && !text.author.trim().is_empty())
    }

    async fn save(self) -> Result<(), AppError> {
        save_book(self).await
    }

    async fn remove(id: String) -> Result<(), AppError> {
        remove_book(id).await
    }

    async fn shift(id: String, way: Way) -> Result<(), AppError> {
        move_book(id, way).await
    }
}

pub(super) fn fields(form: Form<BookEntry>, passages: RwSignal<Vec<QuoteEntry>>) -> AnyView {
    let i18n = use_i18n();
    let options = Signal::derive(move || {
        let locale = i18n.get_locale();
        passages.with(|quotes| {
            quotes
                .iter()
                .filter_map(|quote| {
                    let text = excerpt(&quote.texts.get(locale).text, 60);
                    Some((
                        quote.slug.clone()?,
                        format!("{} · {text}", quote.name(locale)),
                    ))
                })
                .collect()
        })
    });
    view! {
        <EntryChoice
            form
            id="book-passage"
            label=|locale| td_string!(locale, library.passage)
            place=at(|book: &mut BookEntry, _| &mut book.passage)
            options
        />
        <EntryField
            form
            id="book-finished"
            label=|locale| td_string!(locale, library.finished)
            hint=|locale| td_string!(locale, library.finished_hint)
            place=at(|book: &mut BookEntry, _| &mut book.finished)
        />
        <LanguageSwitch form />
        <EntryField
            form
            id="book-title"
            label=|locale| td_string!(locale, library.book)
            place=at(|book: &mut BookEntry, locale| &mut book.texts.get_mut(locale).title)
            required=true
            told=true
        />
        <EntryField
            form
            id="book-author"
            label=|locale| td_string!(locale, library.author)
            place=at(|book: &mut BookEntry, locale| &mut book.texts.get_mut(locale).author)
            required=true
            told=true
        />
        <EntryField
            form
            id="book-note"
            label=|locale| td_string!(locale, library.note)
            hint=|locale| td_string!(locale, library.note_hint)
            place=at(|book: &mut BookEntry, locale| &mut book.texts.get_mut(locale).note)
            kind=Entry::Text(5)
            told=true
        />
    }
    .into_any()
}
