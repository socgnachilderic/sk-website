//! The owner's résumé in the workshop: the catalogue, one tab per kind of
//! item and one for the skill groups, and the profile that opens it.

mod angles;
mod group;
mod item;
mod profile;

use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::hooks::use_query_map;

pub(crate) use self::profile::AdminProfilePage;
use super::entry::{Entries, EntryPanel, EntrySection, EntryTable};
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Page;
use crate::features::catalogue::{CatalogueView, GroupEntry, ItemEntry, Kind, fetch_catalogue};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{PageHead, Tab, Tabs};

/// A tab of the catalogue: the items of a kind, or the skill groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Items(Kind),
    Groups,
}

impl View {
    const ALL: [Self; 5] = [
        Self::Items(Kind::Experience),
        Self::Items(Kind::Education),
        Self::Items(Kind::Certification),
        Self::Items(Kind::Skill),
        Self::Groups,
    ];

    fn code(self) -> &'static str {
        match self {
            Self::Items(kind) => kind.code(),
            Self::Groups => "groups",
        }
    }

    fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Items(kind) => kind.plural(locale),
            Self::Groups => td_string!(locale, catalogue.groups),
        }
    }
}

const DATED: &[fn(Locale) -> &'static str] = &[
    |locale| td_string!(locale, catalogue.item_title),
    |locale| td_string!(locale, catalogue.organisation),
    |locale| td_string!(locale, catalogue.period),
];
const SKILLS: &[fn(Locale) -> &'static str] = &[
    |locale| td_string!(locale, catalogue.item_title),
    |locale| td_string!(locale, catalogue.group),
];
const GROUPS: &[fn(Locale) -> &'static str] = &[|locale| td_string!(locale, catalogue.group)];

/// `/{lang}/admin/catalogue?view=…`.
#[component]
pub(crate) fn AdminCataloguePage() -> impl IntoView {
    let i18n = use_i18n();
    let query = use_query_map();
    let view = Memo::new(move |_| {
        let asked = query.read().get("view").unwrap_or_default();
        View::ALL
            .into_iter()
            .find(|view| view.code() == asked)
            .unwrap_or(View::ALL[0])
    });
    let catalogue = Resource::new(|| (), |()| fetch_catalogue());
    let changed = Callback::new(move |()| catalogue.refetch());
    let items = Entries::<ItemEntry>::new(changed);
    let groups = Entries::<GroupEntry>::new(changed);
    // The groups a skill may go in, for the panel outside the list.
    let known_groups = RwSignal::new(Vec::<GroupEntry>::new());
    Effect::new(move |_| {
        if let Some(Ok(catalogue)) = catalogue.get() {
            known_groups.set(catalogue.groups);
        }
    });
    let add = move |_| match view.get_untracked() {
        View::Items(kind) => items.edit(ItemEntry {
            kind,
            group: known_groups.with_untracked(|groups| {
                groups
                    .first()
                    .and_then(|group| group.slug.clone())
                    .filter(|_| !kind.is_dated())
                    .unwrap_or_default()
            }),
            ..ItemEntry::default()
        }),
        View::Groups => groups.edit(GroupEntry::default()),
    };
    let draw = Callback::new(move |catalogue: CatalogueView| {
        view! { <Listed catalogue view items groups /> }.into_any()
    });

    view! {
        <Workshop
            section=Section::Catalogue
            title=|locale, name| td_string!(locale, catalogue.title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.catalogue).to_owned())
                lead=|locale| td_string!(locale, catalogue.lead)
            >
                <a class="btn btn-line" href=move || Page::Resume.path(i18n.get_locale())>
                    {move || t_string!(i18n, entry.view)}
                </a>
                <button class="btn" type="button" aria-haspopup="dialog" on:click=add>
                    <Icon icon=icondata_lu::LuPlus />
                    {move || t_string!(i18n, catalogue.add)}
                </button>
            </PageHead>
            {move || view! {
                <Tabs label=move || t_string!(i18n, catalogue.views).to_owned() tabs=tabs(view.get()) />
            }}
            <EntryPanel entries=items id="item-panel" fields=Callback::new(move |form| item::fields(form, known_groups)) />
            <EntryPanel entries=groups id="group-panel" fields=Callback::new(group::fields) />
            <EntrySection list=catalogue draw />
        </Workshop>
    }
}

fn tabs(current: View) -> Vec<Tab> {
    let i18n = use_i18n();
    View::ALL
        .into_iter()
        .map(|view| Tab {
            href: Signal::derive(move || {
                format!(
                    "{}?view={}",
                    Page::AdminCatalogue.path(i18n.get_locale()),
                    view.code()
                )
            }),
            label: Signal::derive(move || view.label(i18n.get_locale()).to_owned()),
            count: Signal::stored(None),
            current: view == current,
        })
        .collect()
}

/// What the open tab lists.
#[component]
fn Listed(
    catalogue: CatalogueView,
    view: Memo<View>,
    items: Entries<ItemEntry>,
    groups: Entries<GroupEntry>,
) -> impl IntoView {
    let i18n = use_i18n();
    let catalogue = StoredValue::new(catalogue);
    let title = move |item: &StoredValue<ItemEntry>| {
        item.with_value(|item| item.texts.get(i18n.get_locale()).title.clone())
    };
    let dated = Callback::new(move |item: ItemEntry| {
        let organisation = item.organisation.clone();
        let started = item.started.clone();
        let ended = item.ended.clone();
        let item = StoredValue::new(item);
        let period = move || {
            if ended.is_empty() {
                format!("{started} → {}", t_string!(i18n, catalogue.ongoing))
            } else {
                format!("{started} → {ended}")
            }
        };
        view! {
            <td class="lead"><span class="t-title">{move || title(&item)}</span></td>
            <td>{organisation}</td>
            <td><span class="t-mono">{period}</span></td>
        }
        .into_any()
    });
    let skill = Callback::new(move |item: ItemEntry| {
        let item = StoredValue::new(item);
        let group = move || {
            let locale = i18n.get_locale();
            item.with_value(|item| {
                catalogue.with_value(|catalogue| {
                    catalogue
                        .groups
                        .iter()
                        .find(|group| group.slug.as_deref() == Some(&*item.group))
                        .map(|group| group.names.get(locale).clone())
                })
            })
        };
        view! {
            <td class="lead"><span class="t-title">{move || title(&item)}</span></td>
            <td>{group}</td>
        }
        .into_any()
    });
    let group = Callback::new(move |group: GroupEntry| {
        view! {
            <td class="lead">
                <span class="t-title">{move || group.names.get(i18n.get_locale()).clone()}</span>
            </td>
        }
        .into_any()
    });
    let empty: [fn(Locale) -> &'static str; 2] = [
        |locale| td_string!(locale, catalogue.empty_title),
        |locale| td_string!(locale, catalogue.empty),
    ];

    move || match view.get() {
        View::Groups => {
            let rows = catalogue.with_value(|catalogue| catalogue.groups.clone());
            view! { <EntryTable entries=groups rows columns=GROUPS cells=group empty ordered=true /> }.into_any()
        }
        View::Items(kind) => {
            let rows = catalogue.with_value(|catalogue| shown(catalogue, kind));

            let (columns, cells) = if kind.is_dated() {
                (DATED, dated)
            } else {
                (SKILLS, skill)
            };

            view! { <EntryTable entries=items rows columns cells empty ordered={!kind.is_dated()} /> }.into_any()
        }
    }
}

/// The items of a kind as the résumé shows them: the dated ones the latest
/// first, the skills group by group.
fn shown(catalogue: &CatalogueView, kind: Kind) -> Vec<ItemEntry> {
    let mut items: Vec<ItemEntry> = catalogue
        .items
        .iter()
        .filter(|item| item.kind == kind)
        .cloned()
        .collect();

    if kind.is_dated() {
        items.sort_by(|a, b| b.started.cmp(&a.started));
    } else {
        items.sort_by_key(|item| {
            catalogue
                .groups
                .iter()
                .position(|group| group.slug.as_deref() == Some(&*item.group))
        });
    }

    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: Kind, slug: &str, started: &str, group: &str) -> ItemEntry {
        ItemEntry {
            slug: Some(slug.to_owned()),
            kind,
            started: started.to_owned(),
            group: group.to_owned(),
            ..ItemEntry::default()
        }
    }

    #[test]
    fn items_are_listed_as_the_resume_shows_them() {
        let group = |slug: &str| GroupEntry {
            slug: Some(slug.to_owned()),
            ..GroupEntry::default()
        };
        let catalogue = CatalogueView {
            groups: vec![group("backend"), group("data")],
            items: vec![
                item(Kind::Experience, "first", "2021-01", ""),
                item(Kind::Skill, "sql", "", "data"),
                item(Kind::Experience, "latest", "2024-01", ""),
                item(Kind::Skill, "rust", "", "backend"),
            ],
            ..CatalogueView::default()
        };
        let slugs = |kind| {
            shown(&catalogue, kind)
                .into_iter()
                .filter_map(|item| item.slug)
                .collect::<Vec<_>>()
        };

        assert_eq!(slugs(Kind::Experience), ["latest", "first"]);
        assert_eq!(slugs(Kind::Skill), ["rust", "sql"]);
    }
}
