use leptos::prelude::*;

use crate::app::pages::entry::{Entry, EntryField, Form, LanguageSwitch, Managed, at};
use crate::features::library::{QuoteEntry, QuoteText, remove_quote, save_quote};
use crate::i18n::{Locale, td_string};
use crate::shared::error::AppError;

/// Whether the quote was written in `locale`: it then takes no
/// translator's note.
fn is_original(quote: &QuoteEntry, locale: Locale) -> bool {
    quote.original_language.trim() == locale.code()
}

impl Managed for QuoteEntry {
    fn id(&self) -> Option<&str> {
        self.slug.as_deref()
    }

    fn name(&self, locale: Locale) -> String {
        let QuoteText { author, work, .. } = self.texts.get(locale);

        if work.is_empty() {
            author.clone()
        } else {
            format!("{author}, {work}")
        }
    }

    fn heading(&self, locale: Locale) -> &'static str {
        if self.slug.is_none() {
            td_string!(locale, library.new_quote)
        } else {
            td_string!(locale, library.edit_quote)
        }
    }

    fn missing(&self) -> Option<Locale> {
        Locale::ALL.into_iter().find(|locale| {
            let text = self.texts.get(*locale);
            text.text.trim().is_empty()
                || text.author.trim().is_empty()
                || (!is_original(self, *locale) && text.translation_note.trim().is_empty())
        })
    }

    async fn save(mut self) -> Result<(), AppError> {
        for locale in Locale::ALL {
            if is_original(&self, locale) {
                self.texts.get_mut(locale).translation_note.clear();
            }
        }

        save_quote(self).await
    }

    async fn remove(id: String) -> Result<(), AppError> {
        remove_quote(id).await
    }
}

pub(super) fn fields(form: Form<QuoteEntry>) -> AnyView {
    let translated = Memo::new(move |_| {
        let locale = form.locale();
        form.values.with(|quote| !is_original(quote, locale))
    });
    view! {
        <EntryField
            form
            id="quote-original"
            label=|locale| td_string!(locale, library.original_language)
            hint=|locale| td_string!(locale, library.original_language_hint)
            place=at(|quote: &mut QuoteEntry, _| &mut quote.original_language)
            required=true
        />
        <LanguageSwitch form />
        <EntryField
            form
            id="quote-text"
            label=|locale| td_string!(locale, library.quote)
            place=at(|quote: &mut QuoteEntry, locale| &mut quote.texts.get_mut(locale).text)
            kind=Entry::Text(4)
            required=true
            told=true
        />
        <EntryField
            form
            id="quote-author"
            label=|locale| td_string!(locale, library.author)
            place=at(|quote: &mut QuoteEntry, locale| &mut quote.texts.get_mut(locale).author)
            required=true
            told=true
        />
        <EntryField
            form
            id="quote-work"
            label=|locale| td_string!(locale, library.work)
            place=at(|quote: &mut QuoteEntry, locale| &mut quote.texts.get_mut(locale).work)
            told=true
        />
        <EntryField
            form
            id="quote-date"
            label=|locale| td_string!(locale, library.date)
            place=at(|quote: &mut QuoteEntry, locale| &mut quote.texts.get_mut(locale).date)
            told=true
        />
        <Show when=move || translated.get()>
            <EntryField
                form
                id="quote-translation"
                label=|locale| td_string!(locale, library.translation_note)
                hint=|locale| td_string!(locale, library.translation_note_hint)
                place=at(|quote: &mut QuoteEntry, locale| {
                    &mut quote.texts.get_mut(locale).translation_note
                })
                required=true
                told=true
            />
        </Show>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_translation_says_who_made_it() {
        let mut quote = QuoteEntry {
            original_language: "fr".to_owned(),
            ..QuoteEntry::default()
        };

        for locale in Locale::ALL {
            let text = quote.texts.get_mut(locale);
            "Il faut cultiver notre jardin.".clone_into(&mut text.text);
            "Voltaire".clone_into(&mut text.author);
        }

        assert_eq!(quote.missing(), Some(Locale::en));
        "translated from French".clone_into(&mut quote.texts.english.translation_note);
        assert_eq!(quote.missing(), None);
    }
}
