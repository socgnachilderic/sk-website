use leptos::prelude::*;

use crate::app::routes::filed_under;
use crate::features::blog::{ArticleCardView, Form, TopicView};
use crate::i18n::{Locale, t_string, td_string, use_i18n};

/// « En anglais » on an article shown in the other language, which its
/// reader did not choose.
pub(crate) fn language_mark(locale: Locale, language: Locale) -> Option<&'static str> {
    (language != locale).then(|| match language {
        Locale::fr => td_string!(locale, blog.in_fr),
        Locale::en => td_string!(locale, blog.in_en),
    })
}

/// An article in a list: its day in the margin, then its title, summary and
/// topics. The whole row leads to it; the topics lead to their list.
#[component]
pub(crate) fn ArticleRow(card: ArticleCardView) -> impl IntoView {
    let i18n = use_i18n();
    let ArticleCardView {
        form,
        language,
        slug,
        title,
        summary,
        published,
        topics,
    } = card;
    let href = form.detail().path(language, &slug);
    let day = move || published.map(|day| day.written(i18n.get_locale()));
    let lang_attr = language.code();
    let mark = move || language_mark(i18n.get_locale(), language);

    view! {
        <article class="article-row">
            <p class="article-day">
                {move || match day() {
                    Some(day) => view! { <time>{day}</time> }.into_any(),
                    None => view! { <span class="draft-tag">{move || t_string!(i18n, blog.draft)}</span> }.into_any(),
                }}
            </p>
            <div class="article-text">
                <h2 lang=lang_attr>
                    <a href=href>{title}</a>
                </h2>
                {(!summary.is_empty()).then(|| view! { <p lang=lang_attr class="article-summary">{summary}</p> })}
                <p class="article-meta">
                    {move || mark().map(|mark| view! { <span class="language-mark">{mark}</span> })}
                    <TopicLinks form topics />
                </p>
            </div>
        </article>
    }
}

/// The topics of an article, each leading to its list.
#[component]
pub(super) fn TopicLinks(form: Form, topics: Vec<TopicView>) -> impl IntoView {
    let i18n = use_i18n();
    topics
        .into_iter()
        .map(|topic| {
            let slug = topic.slug;
            view! {
                <a class="topic-tag" href=move || filed_under(form.page(), i18n.get_locale(), Some(&slug))>
                    {topic.name}
                </a>
            }
        })
        .collect_view()
}
