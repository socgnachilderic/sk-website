use leptos::prelude::*;

use crate::app::pages::articles_language_mark;
use crate::app::routes::{Detail, Page};
use crate::features::blog::{ArticleCardView, fetch_featured_articles};
use crate::i18n::{Locale, t_string, use_i18n};

/// The articles the owner put forward, as cards leading to them. Absent
/// while there are none.
#[component]
pub(super) fn FeaturedArticles() -> impl IntoView {
    let i18n = use_i18n();
    let articles = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_featured_articles(lang.code().to_owned()),
    );
    view! {
        <Transition>
            {move || Suspend::new(async move {
                let articles = articles.await.unwrap_or_default();
                (!articles.is_empty()).then(|| view! {
                    <section class="featured-articles layout-container" aria-labelledby="featured-title">
                        <span class="layer">{move || t_string!(i18n, home.featured.layer)}</span>
                        <div class="featured-head">
                            <h2 id="featured-title">{move || t_string!(i18n, home.featured.heading)}</h2>
                            <a class="pencil" href=move || Page::Articles.path(i18n.get_locale())>
                                {move || t_string!(i18n, home.featured.all)}
                            </a>
                        </div>
                        <ul>
                            {articles.into_iter().map(|card| view! { <FeaturedCard card /> }).collect_view()}
                        </ul>
                    </section>
                })
            })}
        </Transition>
    }
}

#[component]
fn FeaturedCard(card: ArticleCardView) -> impl IntoView {
    let i18n = use_i18n();
    let ArticleCardView {
        language,
        slug,
        title,
        summary,
        published,
        ..
    } = card;
    let href = {
        let language = language.clone();
        move || {
            let lang = Locale::from_code(&language).unwrap_or(i18n.get_locale());
            Detail::Article.path(lang, &slug)
        }
    };
    let lang_attr = language.clone();
    view! {
        <li class="post-card">
            <p class="post-meta">
                <span>{move || published.map(|day| day.written(i18n.get_locale()))}</span>
                <span>{move || articles_language_mark(i18n.get_locale(), &language)}</span>
            </p>
            <h3 lang=lang_attr.clone()>{title}</h3>
            {(!summary.is_empty()).then(|| view! { <p lang=lang_attr>{summary}</p> })}
            <a class="pencil" href=href>
                {move || t_string!(i18n, home.featured.read)}
            </a>
        </li>
    }
}
