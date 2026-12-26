use leptos::prelude::*;

use crate::app::pages::entry::{EntryField, Form, Managed, at};
use crate::features::catalogue::{
    GroupEntry, move_skill_group, remove_skill_group, save_skill_group,
};
use crate::features::library::Way;
use crate::i18n::{Locale, td_string};
use crate::shared::error::AppError;

impl Managed for GroupEntry {
    fn id(&self) -> Option<&str> {
        self.slug.as_deref()
    }

    fn name(&self, locale: Locale) -> String {
        self.names.get(locale).clone()
    }

    fn heading(&self, locale: Locale) -> &'static str {
        if self.slug.is_none() {
            td_string!(locale, catalogue.creating.group)
        } else {
            td_string!(locale, catalogue.editing.group)
        }
    }

    fn missing(&self) -> Option<Locale> {
        self.names.missing(|name| !name.trim().is_empty())
    }

    async fn save(self) -> Result<(), AppError> {
        save_skill_group(self).await
    }

    async fn remove(id: String) -> Result<(), AppError> {
        remove_skill_group(id).await
    }

    async fn shift(id: String, way: Way) -> Result<(), AppError> {
        move_skill_group(id, way).await
    }
}

/// Two short names: both show at once.
pub(super) fn fields(form: Form<GroupEntry>) -> AnyView {
    view! {
        <EntryField
            form
            id="group-french"
            label=|locale| td_string!(locale, filing.french_name)
            place=at(|group: &mut GroupEntry, _| &mut group.names.french)
            required=true
        />
        <EntryField
            form
            id="group-english"
            label=|locale| td_string!(locale, filing.english_name)
            place=at(|group: &mut GroupEntry, _| &mut group.names.english)
            required=true
        />
    }
    .into_any()
}
