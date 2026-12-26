use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::card::ArticleRow;
use super::topics::TopicFilter;
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::features::blog::{ArticlesView, Form, fetch_articles};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};

/// The articles, the latest first, filtered by the address' `topic`.
#[component]
pub(crate) fn ArticlesPage() -> impl IntoView {
    view! { <WritingsPage form=Form::Article /> }
}

/// The programming workshops, browsed like the articles.
#[component]
pub(crate) fn WorkshopsPage() -> impl IntoView {
    view! { <WritingsPage form=Form::Workshop /> }
}

#[component]
fn WritingsPage(form: Form) -> impl IntoView {
    let i18n = use_i18n();
    let query = use_query_map();
    let topic = Memo::new(move |_| query.read().get("topic"));
    let list = Resource::new(
        move || (i18n.get_locale(), topic.get()),
        move |(lang, topic)| fetch_articles(lang, form, topic),
    );

    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || form.list_title(i18n.get_locale(), &name));
            view! {
                <PageMeta title page=Some(form.page()) />
                <SiteHeader owner=owner.clone() />
                <main class="articles layout-container" id="content" tabindex="-1">
                    <header class="articles-intro">
                        <span class="layer">{move || form.kicker(i18n.get_locale())}</span>
                        <h1>{move || form.heading(i18n.get_locale())}</h1>
                        <p>{move || form.lede(i18n.get_locale())}</p>
                    </header>
                    <Transition>
                        {move || Suspend::new(async move {
                            match list.await {
                                Ok(found) => view! { <ArticleList form found current=topic.get_untracked() /> }.into_any(),
                                Err(_) => view! {
                                    <p class="articles-note" role="alert">{move || form.unavailable(i18n.get_locale())}</p>
                                }.into_any(),
                            }
                        })}
                    </Transition>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}

/// The topics, then the articles, or why there are none.
#[component]
fn ArticleList(form: Form, found: ArticlesView, current: Option<String>) -> impl IntoView {
    let i18n = use_i18n();
    let ArticlesView { articles, topics } = found;
    let count = articles.len();
    let filtered = current.is_some();
    let has_topics = !topics.is_empty() || filtered;

    view! {
        {has_topics.then(|| view! { <TopicFilter form current topics /> })}
        <p class="articles-count" aria-live="polite">
            {move || form.shown(i18n.get_locale(), count)}
        </p>
        {if count > 0 {
            view! {
                <div class="article-list">
                    {articles.into_iter().map(|card| view! { <ArticleRow card /> }).collect_view()}
                </div>
            }
                .into_any()
        } else if filtered {
            view! {
                <div class="articles-empty">
                    <h2>{move || form.empty_heading(i18n.get_locale())}</h2>
                    <p>{move || form.empty_body(i18n.get_locale())}</p>
                    <a class="btn btn-line" href=move || form.page().path(i18n.get_locale())>
                        {move || t_string!(i18n, blog.clear)}
                    </a>
                </div>
            }
                .into_any()
        } else {
            view! { <p class="articles-note">{move || form.none_yet(i18n.get_locale())}</p> }.into_any()
        }}
    }
}
