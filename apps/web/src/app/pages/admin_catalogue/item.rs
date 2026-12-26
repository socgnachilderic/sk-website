use leptos::prelude::*;

use super::angles::Angles;
use crate::app::pages::entry::{Entry, EntryChoice, EntryField, Form, LanguageSwitch, Managed, at};
use crate::features::catalogue::{GroupEntry, ItemEntry, Kind, move_item, remove_item, save_item};
use crate::features::library::Way;
use crate::i18n::{Locale, td_string, use_i18n};
use crate::shared::error::AppError;

impl Managed for ItemEntry {
    fn id(&self) -> Option<&str> {
        self.slug.as_deref()
    }

    fn name(&self, locale: Locale) -> String {
        let title = &self.texts.get(locale).title;

        if self.organisation.is_empty() {
            title.clone()
        } else {
            format!("{title}, {}", self.organisation)
        }
    }

    fn heading(&self, locale: Locale) -> &'static str {
        match (self.slug.is_none(), self.kind) {
            (true, Kind::Experience) => td_string!(locale, catalogue.creating.experience),
            (true, Kind::Education) => td_string!(locale, catalogue.creating.education),
            (true, Kind::Certification) => td_string!(locale, catalogue.creating.certification),
            (true, Kind::Skill) => td_string!(locale, catalogue.creating.skill),
            (false, Kind::Experience) => td_string!(locale, catalogue.editing.experience),
            (false, Kind::Education) => td_string!(locale, catalogue.editing.education),
            (false, Kind::Certification) => td_string!(locale, catalogue.editing.certification),
            (false, Kind::Skill) => td_string!(locale, catalogue.editing.skill),
        }
    }

    fn missing(&self) -> Option<Locale> {
        Locale::ALL.into_iter().find(|locale| {
            let blank = |text: &str| text.trim().is_empty();
            blank(&self.texts.get(*locale).title)
                || self.angles.iter().any(|angle| {
                    let text = angle.texts.get(*locale);
                    blank(&text.summary) && blank(&text.highlights)
                })
        })
    }

    async fn save(self) -> Result<(), AppError> {
        save_item(self).await
    }

    async fn remove(id: String) -> Result<(), AppError> {
        remove_item(id).await
    }

    async fn shift(id: String, way: Way) -> Result<(), AppError> {
        move_item(id, way).await
    }
}

pub(super) fn fields(form: Form<ItemEntry>, groups: RwSignal<Vec<GroupEntry>>) -> AnyView {
    // The kind never changes while the panel is open.
    let kind = form.values.with_untracked(|item| item.kind);

    let facts = if kind.is_dated() {
        view! { <Dated form /> }.into_any()
    } else {
        view! { <InGroup form groups /> }.into_any()
    };

    view! {
        {facts}
        <EntryField
            form
            id="item-technologies"
            label=|locale| td_string!(locale, catalogue.technologies)
            hint=|locale| td_string!(locale, catalogue.technologies_hint)
            place=at(|item: &mut ItemEntry, _| &mut item.technologies)
        />
        <EntryField
            form
            id="item-link"
            label=|locale| td_string!(locale, catalogue.link)
            place=at(|item: &mut ItemEntry, _| &mut item.link)
            kind=Entry::Url
            placeholder=Signal::stored("https://".to_owned())
        />
        <LanguageSwitch form />
        <EntryField
            form
            id="item-title"
            label=|locale| td_string!(locale, catalogue.item_title)
            place=at(|item: &mut ItemEntry, locale| &mut item.texts.get_mut(locale).title)
            required=true
            told=true
        />
        {kind.is_dated().then(|| view! {
            <EntryField
                form
                id="item-subtitle"
                label=|locale| td_string!(locale, catalogue.subtitle)
                place=at(|item: &mut ItemEntry, locale| &mut item.texts.get_mut(locale).subtitle)
                told=true
            />
            <EntryField
                form
                id="item-place"
                label=|locale| td_string!(locale, catalogue.place)
                place=at(|item: &mut ItemEntry, locale| &mut item.texts.get_mut(locale).place)
                told=true
            />
        })}
        <EntryField
            form
            id="item-summary"
            label=|locale| td_string!(locale, catalogue.summary)
            place=at(|item: &mut ItemEntry, locale| &mut item.texts.get_mut(locale).summary)
            kind=Entry::Text(3)
            told=true
        />
        <EntryField
            form
            id="item-highlights"
            label=|locale| td_string!(locale, catalogue.highlights)
            hint=|locale| td_string!(locale, catalogue.one_per_line)
            place=at(|item: &mut ItemEntry, locale| &mut item.texts.get_mut(locale).highlights)
            kind=Entry::Text(6)
            told=true
        />
        <Angles form />
    }
    .into_any()
}

/// Where and when, for what is dated.
#[component]
fn Dated(form: Form<ItemEntry>) -> impl IntoView {
    view! {
        <EntryField
            form
            id="item-organisation"
            label=|locale| td_string!(locale, catalogue.organisation)
            place=at(|item: &mut ItemEntry, _| &mut item.organisation)
            required=true
        />
        <div class="two">
            <EntryField
                form
                id="item-started"
                label=|locale| td_string!(locale, catalogue.started)
                hint=|locale| td_string!(locale, entry.month_hint)
                place=at(|item: &mut ItemEntry, _| &mut item.started)
                kind=Entry::Month
                required=true
            />
            <EntryField
                form
                id="item-ended"
                label=|locale| td_string!(locale, catalogue.ended)
                hint=|locale| td_string!(locale, catalogue.ended_hint)
                place=at(|item: &mut ItemEntry, _| &mut item.ended)
                kind=Entry::Month
            />
        </div>
    }
}

/// The group a skill is shown in.
#[component]
fn InGroup(form: Form<ItemEntry>, groups: RwSignal<Vec<GroupEntry>>) -> impl IntoView {
    let i18n = use_i18n();
    let options = Signal::derive(move || {
        let locale = i18n.get_locale();
        groups.with(|groups| {
            groups
                .iter()
                .filter_map(|group| Some((group.slug.clone()?, group.names.get(locale).clone())))
                .collect()
        })
    });
    view! {
        <EntryChoice
            form
            id="item-group"
            label=|locale| td_string!(locale, catalogue.group)
            place=at(|item: &mut ItemEntry, _| &mut item.group)
            options
        />
    }
}
