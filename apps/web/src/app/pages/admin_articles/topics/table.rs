use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::features::blog::{OwnerTopicView, remove_topic};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{EmptyState, Skeleton, Toaster, Tooltip};
use crate::shared::hydration::use_hydrated;

/// The topics in a table, in the order readers' filters show them.
#[component]
pub(super) fn TopicTable(
    topics: Resource<Result<Vec<OwnerTopicView>, ServerFnError>>,
    /// Opens the form, for a topic to rename or (`None`) a new one.
    start: Callback<Option<OwnerTopicView>>,
    /// Called once the topics have changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    // Removals waiting for their notification to end.
    let hidden = RwSignal::new(Vec::<String>::new());
    view! {
        <section class="card table-card">
            <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                {move || Suspend::new(async move {
                    match topics.await {
                        Ok(topics) if topics.is_empty() => view! {
                            <EmptyState
                                title=Signal::derive(move || t_string!(i18n, filing.topics_tab).to_owned())
                                body=Signal::derive(move || t_string!(i18n, filing.topics_empty).to_owned())
                            >
                                <button class="btn btn-line" type="button" on:click=move |_| start.run(None)>
                                    {move || t_string!(i18n, filing.new_topic)}
                                </button>
                            </EmptyState>
                        }
                            .into_any(),
                        Ok(topics) => view! { <Rows topics hidden start changed /> }.into_any(),
                        Err(_) => view! {
                            <p class="hint" role="alert">{move || t_string!(i18n, writing.unavailable)}</p>
                        }
                            .into_any(),
                    }
                })}
            </Transition>
        </section>
    }
}

#[component]
fn Rows(
    topics: Vec<OwnerTopicView>,
    hidden: RwSignal<Vec<String>>,
    start: Callback<Option<OwnerTopicView>>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let topics = StoredValue::new(topics);
    let rows = Memo::new(move |_| {
        let hidden = hidden.get();
        topics.with_value(|topics| {
            topics
                .iter()
                .filter(|topic| !hidden.contains(&topic.slug))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    view! {
        <div class="table-wrap">
            <table class="schedule">
                <thead>
                    <tr>
                        <th scope="col">{move || t_string!(i18n, filing.french_name)}</th>
                        <th scope="col">{move || t_string!(i18n, filing.english_name)}</th>
                        <th scope="col" class="hide-sm">{move || t_string!(i18n, filing.slug)}</th>
                        <th scope="col" class="num">{move || t_string!(i18n, filing.articles_tab)}</th>
                        <th scope="col">
                            <span class="sr-only">{move || t_string!(i18n, filing.actions)}</span>
                        </th>
                    </tr>
                </thead>
                <tbody>
                    <For each=move || rows.get() key=|topic| topic.slug.clone() let(topic)>
                        <TopicRow topic hidden start changed />
                    </For>
                </tbody>
            </table>
        </div>
    }
}

#[component]
fn TopicRow(
    topic: OwnerTopicView,
    hidden: RwSignal<Vec<String>>,
    start: Callback<Option<OwnerTopicView>>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let shown = StoredValue::new(topic.clone());
    let name = move || shown.with_value(|topic| topic.name(i18n.get_locale().code()).to_owned());
    let remove = move |_| {
        let locale = i18n.get_locale_untracked();
        let slug = shown.with_value(|topic| topic.slug.clone());
        let named = shown.with_value(|topic| topic.name(locale.code()).to_owned());
        hidden.update(|hidden| hidden.push(slug.clone()));
        let show_again = {
            let slug = slug.clone();
            move || hidden.update(|hidden| hidden.retain(|known| *known != slug))
        };
        let act = {
            let show_again = show_again.clone();
            move || {
                spawn_local(async move {
                    if remove_topic(slug).await.is_err() {
                        toaster.fail(td_string!(locale, filing.failed).to_owned());
                        show_again();
                    }
                    changed.run(());
                });
            }
        };
        toaster.defer(
            td_string!(locale, filing.topic_deleted, name = named).to_string(),
            act,
            show_again,
        );
    };
    let OwnerTopicView {
        slug,
        french,
        english,
        articles,
    } = topic;
    view! {
        <tr>
            <td class="lead"><span class="t-title" lang="fr">{french}</span></td>
            <td><span class="t-title" lang="en">{english}</span></td>
            <td class="hide-sm"><span class="t-mono">{slug}</span></td>
            <td class="num"><span class="t-mono">{articles}</span></td>
            <td class="end">
                <span class="row-actions">
                    <Tooltip text=move || t_string!(i18n, filing.rename).to_owned()>
                        <button
                            type="button"
                            class="ghost"
                            aria-haspopup="dialog"
                            aria-label=move || t_string!(i18n, filing.rename_named, name = name()).to_string()
                            disabled=move || !hydrated.get()
                            on:click=move |_| start.run(Some(shown.get_value()))
                        >
                            <Icon icon=icondata_lu::LuPencil />
                        </button>
                    </Tooltip>
                    <Tooltip text=move || t_string!(i18n, filing.delete_topic).to_owned()>
                        <button
                            type="button"
                            class="ghost danger"
                            aria-label=move || t_string!(i18n, filing.delete_topic_named, name = name()).to_string()
                            disabled=move || !hydrated.get()
                            on:click=remove
                        >
                            <Icon icon=icondata_lu::LuTrash2 />
                        </button>
                    </Tooltip>
                </span>
            </td>
        </tr>
    }
}
