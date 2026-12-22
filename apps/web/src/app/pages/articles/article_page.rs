use leptos::prelude::*;
use leptos_router::components::Redirect;
use leptos_router::hooks::use_params_map;

use super::card::TopicLinks;
use crate::app::layout::{PageMeta, PageTranslations, SiteFooter, SiteHeader, WithOwner};
use crate::app::pages::{NotFoundPage, UnavailablePage};
use crate::app::routes::{Detail, Page};
use crate::features::blog::{ArticleAnswer, ArticleView, fetch_article};
use crate::features::document::DocumentBlocks;
use crate::features::profile::OwnerIdentity;
use crate::i18n::{Locale, t_string, td_string, use_i18n};

#[component]
pub(crate) fn ArticlePage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let article = Resource::new(
        move || {
            (
                i18n.get_locale(),
                params.read().get("slug").unwrap_or_default(),
            )
        },
        |(lang, slug)| fetch_article(lang.code().to_owned(), slug),
    );

    view! {
        <Transition>
            {move || Suspend::new(async move {
                match article.await {
                    Ok(ArticleAnswer::Found(article)) => view! { <ArticleSheet article=*article /> }.into_any(),
                    Ok(ArticleAnswer::Elsewhere { language, slug, title }) => {
                        match language.parse::<Locale>().ok() {
                            // Told in the reader's language, at its own address.
                            Some(lang) if lang == i18n.get_locale_untracked() => {
                                view! { <Redirect path=Detail::Article.path(lang, &slug) /> }.into_any()
                            }
                            Some(lang) => view! { <Untranslated lang slug title /> }.into_any(),
                            None => view! { <NotFoundPage /> }.into_any(),
                        }
                    }
                    Ok(ArticleAnswer::Missing) => view! { <NotFoundPage /> }.into_any(),
                    Err(_) => view! { <UnavailablePage /> }.into_any(),
                }
            })}
        </Transition>
    }
}

/// The article's address in each language it is told in, its own first.
fn addresses(article: &ArticleView) -> Vec<(Locale, String)> {
    std::iter::once((article.language.as_str(), article.slug.as_str()))
        .chain(
            article
                .translations
                .iter()
                .map(|(language, slug)| (language.as_str(), slug.as_str())),
        )
        .filter_map(|(language, slug)| {
            language
                .parse::<Locale>()
                .ok()
                .map(|lang| (lang, Detail::Article.path(lang, slug)))
        })
        .collect()
}

/// « Read in English », written in the language it leads to.
fn read_in(lang: Locale) -> &'static str {
    match lang {
        Locale::fr => td_string!(Locale::fr, article.read_fr),
        Locale::en => td_string!(Locale::en, article.read_en),
    }
}

#[component]
fn ArticleSheet(article: ArticleView) -> impl IntoView {
    let i18n = use_i18n();
    let paths = addresses(&article);
    provide_context(PageTranslations(paths.clone()));
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let ArticleView {
                title,
                summary,
                blocks,
                published,
                revised,
                topics,
                draft,
                ..
            } = article.clone();
            let name = owner.full_name();
            let heading = title.clone();
            let page_title = Signal::derive(move || {
                t_string!(i18n, article.title, article = &heading, name = &name).to_string()
            });
            // The link preview says what the article is about, or the site's
            // usual line while it has no summary.
            let share = {
                let summary = summary.clone();
                Signal::derive(move || {
                    if summary.is_empty() {
                        t_string!(i18n, meta.share_description).to_owned()
                    } else {
                        summary.clone()
                    }
                })
            };
            let others: Vec<(Locale, String)> = paths
                .iter()
                .skip(1)
                .cloned()
                .collect();
            let dates = move || {
                let locale = i18n.get_locale();
                let first = published.map(|day| {
                    td_string!(locale, blog.published_on, date = day.written(locale)).to_string()
                });
                let again = revised.map(|day| {
                    td_string!(locale, blog.revised_on, date = day.written(locale)).to_string()
                });
                match (first, again) {
                    (Some(first), Some(again)) => Some(format!("{first} · {again}")),
                    (first, _) => first,
                }
            };
            let has_topics = !topics.is_empty();
            view! {
                <PageMeta title=page_title page=None addresses=paths.clone() share />
                <SiteHeader owner=owner.clone() />
                <main class="article-page" id="content" tabindex="-1">
                    <article class="article layout-container">
                        <header class="article-head">
                            <a class="back-link" href=move || Page::Articles.path(i18n.get_locale())>
                                {move || t_string!(i18n, article.back)}
                            </a>
                            <h1>{title}</h1>
                            {(!summary.is_empty()).then(|| view! { <p class="article-lede">{summary}</p> })}
                            <p class="article-dates">
                                {move || dates().map(|dates| view! { <span>{dates}</span> })}
                                {others
                                    .into_iter()
                                    .map(|(lang, path)| view! {
                                        <a class="article-translation" href=path hreflang=lang.code() lang=lang.code()>
                                            {read_in(lang)}
                                        </a>
                                    })
                                    .collect_view()}
                            </p>
                            {draft.then(|| view! {
                                <p class="draft-note" role="note">{move || t_string!(i18n, article.draft_note)}</p>
                            })}
                        </header>
                        <div class="article-body prose">
                            <DocumentBlocks blocks />
                        </div>
                        {has_topics.then(|| view! {
                            <footer class="article-foot">
                                <span class="chip-row-label">{move || t_string!(i18n, article.topics)}</span>
                                <TopicLinks topics />
                            </footer>
                        })}
                    </article>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}

/// The article exists, but not in the reader's language: say so, and lead to
/// the language it is told in. Kept out of search engines: the article
/// itself is indexed at its own address.
#[component]
fn Untranslated(lang: Locale, slug: String, title: String) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let page_title = Signal::derive(move || {
                t_string!(i18n, article.untranslated_title, name = &name).to_string()
            });
            let path = Detail::Article.path(lang, &slug);
            let title = title.clone();
            let body = move || match lang {
                Locale::fr => t_string!(i18n, article.untranslated_body_fr),
                Locale::en => t_string!(i18n, article.untranslated_body_en),
            };
            view! {
                <PageMeta title=page_title page=None />
                <SiteHeader owner=owner.clone() />
                <main class="article-page" id="content" tabindex="-1">
                    <section class="article layout-container article-untranslated">
                        <a class="back-link" href=move || Page::Articles.path(i18n.get_locale())>
                            {move || t_string!(i18n, article.back)}
                        </a>
                        <h1>{move || t_string!(i18n, article.untranslated_heading)}</h1>
                        <p>{body}</p>
                        <a class="untranslated-link" href=path hreflang=lang.code() lang=lang.code()>
                            <span class="layer">{read_in(lang)}</span>
                            <strong>{title}</strong>
                        </a>
                    </section>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
