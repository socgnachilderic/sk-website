use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::card::ArticleRow;
use super::topics::TopicFilter;
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::routes::Page;
use crate::features::blog::{ArticlesView, fetch_articles};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};

/// The articles, the latest first, filtered by the address' `topic`.
#[component]
pub(crate) fn ArticlesPage() -> impl IntoView {
    let i18n = use_i18n();
    let query = use_query_map();
    let topic = Memo::new(move |_| query.read().get("topic"));
    let list = Resource::new(
        move || (i18n.get_locale(), topic.get()),
        |(lang, topic)| fetch_articles(lang.code().to_owned(), topic),
    );

    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || t_string!(i18n, blog.title, name = &name).to_string());
            view! {
                <PageMeta title page=Some(Page::Articles) />
                <SiteHeader owner=owner.clone() />
                <main class="articles layout-container" id="content" tabindex="-1">
                    <header class="articles-intro">
                        <span class="layer">{move || t_string!(i18n, blog.kicker)}</span>
                        <h1>{move || t_string!(i18n, blog.heading)}</h1>
                        <p>{move || t_string!(i18n, blog.lede)}</p>
                    </header>
                    <Transition>
                        {move || Suspend::new(async move {
                            match list.await {
                                Ok(found) => view! { <ArticleList found current=topic.get_untracked() /> }.into_any(),
                                Err(_) => view! {
                                    <p class="articles-note" role="alert">{move || t_string!(i18n, blog.unavailable)}</p>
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
fn ArticleList(found: ArticlesView, current: Option<String>) -> impl IntoView {
    let i18n = use_i18n();
    let ArticlesView { articles, topics } = found;
    let count = articles.len();
    let filtered = current.is_some();
    let has_topics = !topics.is_empty() || filtered;

    view! {
        {has_topics.then(|| view! { <TopicFilter current topics /> })}
        <p class="articles-count" aria-live="polite">
            {move || t_string!(i18n, blog.shown, count = count)}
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
                    <h2>{move || t_string!(i18n, blog.empty_heading)}</h2>
                    <p>{move || t_string!(i18n, blog.empty_body)}</p>
                    <a class="btn btn-line" href=move || Page::Articles.path(i18n.get_locale())>
                        {move || t_string!(i18n, blog.clear)}
                    </a>
                </div>
            }
                .into_any()
        } else {
            view! { <p class="articles-note">{move || t_string!(i18n, blog.none_yet)}</p> }.into_any()
        }}
    }
}
