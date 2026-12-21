use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::app::routes::Page;
use crate::features::blog::{OwnerTopicView, feature_article, file_article, list_owner_topics};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Checkbox, Drawer, Skeleton, Toaster};
use crate::shared::hydration::use_hydrated;

/// How the article is filed, the same in every language: its topics and
/// whether the home page puts it forward. A button opens it in a panel
/// beside the sheet; each change is sent at once.
#[component]
pub(super) fn Filing(
    id: String,
    /// The slugs of its topics, in its order.
    topics: Vec<String>,
    featured: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let open = RwSignal::new(false);
    let chosen = RwSignal::new(topics);
    let featured = RwSignal::new(featured);
    let id = StoredValue::new(id);
    let known = Resource::new(|| (), |()| list_owner_topics());

    view! {
        <button
            class="btn btn-line"
            type="button"
            aria-haspopup="dialog"
            disabled=move || !hydrated.get()
            on:click=move |_| open.set(true)
        >
            <Icon icon=icondata_lu::LuTags />
            {move || t_string!(i18n, filing.settings)}
        </button>
        <Drawer
            open
            id="article-filing"
            title=Signal::derive(move || t_string!(i18n, filing.settings).to_owned())
            lead=Signal::derive(move || t_string!(i18n, filing.settings_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <fieldset class="filing-group">
                <legend>{move || t_string!(i18n, filing.topics_label)}</legend>
                <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                    {move || Suspend::new(async move {
                        match known.await {
                            Ok(topics) if !topics.is_empty() => {
                                view! { <TopicChoices id topics chosen /> }.into_any()
                            }
                            Ok(_) => view! { <p class="hint">{move || t_string!(i18n, filing.no_topics)}</p> }.into_any(),
                            Err(_) => view! {
                                <p class="hint" role="alert">{move || t_string!(i18n, writing.unavailable)}</p>
                            }
                            .into_any(),
                        }
                    })}
                </Transition>
                <a class="more-link" href=move || Page::AdminTopics.path(i18n.get_locale())>
                    {move || t_string!(i18n, filing.manage_topics)}
                </a>
            </fieldset>
            <fieldset class="filing-group">
                <legend>{move || t_string!(i18n, filing.featured)}</legend>
                <FeatureChoice id featured />
            </fieldset>
        </Drawer>
    }
}

/// A box per topic, in the owner's order; ticking one files the article
/// under it at once.
#[component]
fn TopicChoices(
    id: StoredValue<String>,
    topics: Vec<OwnerTopicView>,
    chosen: RwSignal<Vec<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let order: Vec<String> = topics.iter().map(|topic| topic.slug.clone()).collect();
    let order = StoredValue::new(order);
    let toggle = move |slug: String, on: bool| {
        let before = chosen.get_untracked();
        // Kept in the owner's order, whatever order they were ticked in.
        let after: Vec<String> = order.with_value(|order| {
            order
                .iter()
                .filter(|known| {
                    if **known == slug {
                        on
                    } else {
                        before.contains(known)
                    }
                })
                .cloned()
                .collect()
        });
        chosen.set(after.clone());
        let locale = i18n.get_locale_untracked();
        spawn_local(async move {
            if file_article(id.get_value(), after).await.is_ok() {
                toaster.say(td_string!(locale, filing.settings_saved).to_owned());
            } else {
                chosen.set(before);
                toaster.fail(td_string!(locale, filing.failed).to_owned());
            }
        });
    };
    view! {
        <ul class="filing-choices">
            {topics
                .into_iter()
                .map(|topic| {
                    let slug = StoredValue::new(topic.slug.clone());
                    let name = StoredValue::new(topic);
                    let shown = move || {
                        name.with_value(|topic| topic.name(i18n.get_locale().code()).to_owned())
                    };
                    view! {
                        <li>
                            <label>
                                <Checkbox
                                    checked=move || chosen.with(|chosen| chosen.contains(&slug.get_value()))
                                    mixed=|| false
                                    label=shown
                                    changed=move |on| toggle(slug.get_value(), on)
                                />
                                <span aria-hidden="true">{shown}</span>
                            </label>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

/// Puts the article forward on the home page, or stops doing so.
#[component]
fn FeatureChoice(id: StoredValue<String>, featured: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let changed = move |on: bool| {
        featured.set(on);
        let locale = i18n.get_locale_untracked();
        spawn_local(async move {
            if feature_article(id.get_value(), on).await.is_ok() {
                toaster.say(td_string!(locale, filing.settings_saved).to_owned());
            } else {
                featured.set(!on);
                toaster.fail(td_string!(locale, filing.failed).to_owned());
            }
        });
    };
    view! {
        <label class="filing-feature">
            <Checkbox
                checked=move || featured.get()
                mixed=|| false
                label=move || t_string!(i18n, filing.feature_label).to_owned()
                changed
            />
            <span aria-hidden="true">{move || t_string!(i18n, filing.feature_label)}</span>
        </label>
        <p class="hint">{move || t_string!(i18n, filing.feature_hint)}</p>
    }
}
