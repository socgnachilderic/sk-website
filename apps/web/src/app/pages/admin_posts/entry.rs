use leptos::prelude::*;

use crate::app::pages::entry::{Entry, EntryChoice, EntryField, Form, LanguageSwitch, Managed, at};
use crate::features::library::{NETWORKS, PostEntry, Way, move_post, remove_post, save_post};
use crate::i18n::{Locale, td_string};
use crate::shared::error::AppError;

impl Managed for PostEntry {
    fn id(&self) -> Option<&str> {
        self.slug.as_deref()
    }

    fn name(&self, locale: Locale) -> String {
        self.texts.get(locale).title.clone()
    }

    fn heading(&self, locale: Locale) -> &'static str {
        if self.slug.is_none() {
            td_string!(locale, library.new_post)
        } else {
            td_string!(locale, library.edit_post)
        }
    }

    fn missing(&self) -> Option<Locale> {
        self.texts
            .missing(|text| !text.title.trim().is_empty() && !text.excerpt.trim().is_empty())
    }

    async fn save(self) -> Result<(), AppError> {
        save_post(self).await
    }

    async fn remove(id: String) -> Result<(), AppError> {
        remove_post(id).await
    }

    async fn shift(id: String, way: Way) -> Result<(), AppError> {
        move_post(id, way).await
    }
}

pub(super) fn fields(form: Form<PostEntry>) -> AnyView {
    let networks = Signal::stored(
        NETWORKS
            .map(|(code, name)| (code.to_owned(), name.to_owned()))
            .to_vec(),
    );
    view! {
        <EntryChoice
            form
            id="post-network"
            label=|locale| td_string!(locale, library.network)
            place=at(|post: &mut PostEntry, _| &mut post.network)
            options=networks
        />
        <EntryField
            form
            id="post-url"
            label=|locale| td_string!(locale, library.url)
            place=at(|post: &mut PostEntry, _| &mut post.url)
            kind=Entry::Url
            placeholder=Signal::stored("https://".to_owned())
            required=true
        />
        <EntryField
            form
            id="post-published"
            label=|locale| td_string!(locale, library.published)
            hint=|locale| td_string!(locale, entry.month_hint)
            place=at(|post: &mut PostEntry, _| &mut post.published)
            kind=Entry::Month
            required=true
        />
        <LanguageSwitch form />
        <EntryField
            form
            id="post-title"
            label=|locale| td_string!(locale, library.post_title)
            place=at(|post: &mut PostEntry, locale| &mut post.texts.get_mut(locale).title)
            required=true
            told=true
        />
        <EntryField
            form
            id="post-excerpt"
            label=|locale| td_string!(locale, library.excerpt)
            place=at(|post: &mut PostEntry, locale| &mut post.texts.get_mut(locale).excerpt)
            kind=Entry::Text(4)
            required=true
            told=true
        />
    }
    .into_any()
}
