use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::features::blog::{OwnerTopicView, remove_topic};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Assurance, ConfirmDialog, EmptyState, Skeleton, Toaster, Tooltip};
use crate::shared::error::AppError;
use crate::shared::hydration::use_hydrated;

/// The topics in a table, in the order readers' filters show them.
#[component]
pub(super) fn TopicTable(
    topics: Resource<Result<Vec<OwnerTopicView>, AppError>>,
    /// Opens the form, for a topic to rename or (`None`) a new one.
    start: Callback<Option<OwnerTopicView>>,
    /// Called once the topics have changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    // Topics removed, until the list is read again.
    let hidden = RwSignal::new(Vec::<String>::new());
    // The topic whose removal is being confirmed.
    let asking = RwSignal::new(None::<OwnerTopicView>);
    let open = RwSignal::new(false);
    let ask = Callback::new(move |topic: OwnerTopicView| {
        asking.set(Some(topic));
        open.set(true);
    });
    let remove = Callback::new(move |()| {
        let Some(topic) = asking.get_untracked() else {
            return;
        };

        let locale = i18n.get_locale_untracked();
        let named = topic.name(locale).to_owned();
        hidden.update(|hidden| hidden.push(topic.slug.clone()));
        spawn_local(async move {
            if remove_topic(topic.slug.clone()).await.is_ok() {
                toaster.say(td_string!(locale, filing.topic_deleted, name = named).to_string());
            } else {
                toaster.fail(td_string!(locale, filing.failed).to_owned());
                hidden.update(|hidden| hidden.retain(|slug| *slug != topic.slug));
            }

            changed.run(());
        });
    });
    // What it costs, said before: the articles filed under it lose it. A
    // topic in use is removed only once its name is typed.
    let said = move |what: fn(crate::i18n::Locale, &OwnerTopicView) -> String| {
        Signal::derive(move || {
            asking.with(|topic| {
                topic
                    .as_ref()
                    .map_or_else(String::new, |topic| what(i18n.get_locale(), topic))
            })
        })
    };
    view! {
        <ConfirmDialog
            open
            id="remove-topic"
            title=said(|locale, topic| {
                td_string!(locale, filing.remove_topic_title, name = topic.name(locale)).to_string()
            })
            lead=said(|locale, topic| {
                if topic.articles == 0 {
                    td_string!(locale, filing.remove_topic_unused).to_owned()
                } else {
                    td_string!(locale, filing.remove_topic_used, count = topic.articles).to_string()
                }
            })
            confirm=Signal::derive(move || t_string!(i18n, filing.delete_topic).to_owned())
            assurance=Signal::derive(move || {
                asking.with(|topic| match topic {
                    Some(topic) if topic.articles > 0 => {
                        Assurance::Typed(topic.name(i18n.get_locale()).to_owned())
                    }
                    _ => Assurance::Answer,
                })
            })
            danger=true
            confirmed=remove
        />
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
                        Ok(topics) => view! { <Rows topics hidden start ask /> }.into_any(),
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
    ask: Callback<OwnerTopicView>,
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
                        <TopicRow topic start ask />
                    </For>
                </tbody>
            </table>
        </div>
    }
}

#[component]
fn TopicRow(
    topic: OwnerTopicView,
    start: Callback<Option<OwnerTopicView>>,
    /// Asks to remove it.
    ask: Callback<OwnerTopicView>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let shown = StoredValue::new(topic.clone());
    let name = move || shown.with_value(|topic| topic.name(i18n.get_locale()).to_owned());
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
                            aria-haspopup="dialog"
                            disabled=move || !hydrated.get()
                            on:click=move |_| ask.run(shown.get_value())
                        >
                            <Icon icon=icondata_lu::LuTrash2 />
                        </button>
                    </Tooltip>
                </span>
            </td>
        </tr>
    }
}
