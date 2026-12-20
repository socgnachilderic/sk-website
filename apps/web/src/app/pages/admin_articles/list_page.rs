use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::hooks::use_query_map;

use super::language_name;
use super::new_form::NewArticleForm;
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Detail;
use crate::features::blog::{ArticleLineView, Standing, list_owner_articles};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Dialog, EmptyState, PageHead, Skeleton};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Moment;

/// What a language's standing reads as, and the pill it wears.
fn standing(locale: Locale, standing: Standing) -> (&'static str, &'static str) {
    match standing {
        Standing::Draft => (td_string!(locale, writing.draft), "draft"),
        Standing::Changed => (td_string!(locale, writing.changed), "warn"),
        Standing::Published => (td_string!(locale, writing.published), "read"),
    }
}

#[component]
pub(crate) fn AdminArticlesPage() -> impl IntoView {
    let i18n = use_i18n();
    let query = use_query_map();
    let creating = RwSignal::new(query.read_untracked().get("new").is_some());
    let lines = Resource::new(
        move || i18n.get_locale(),
        |lang| list_owner_articles(lang.code().to_owned()),
    );

    view! {
        <Workshop
            section=Section::Articles
            title=|locale, name| td_string!(locale, writing.title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.articles).to_owned())
                lead=|locale| td_string!(locale, writing.lead)
            >
                <button class="btn" type="button" aria-haspopup="dialog" on:click=move |_| creating.set(true)>
                    <Icon icon=icondata_lu::LuPlus />
                    {move || t_string!(i18n, writing.new_article)}
                </button>
            </PageHead>
            <Dialog
                open=creating
                id="new-article"
                title=Signal::derive(move || t_string!(i18n, writing.new_article).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
            >
                <NewArticleForm close=Callback::new(move |()| creating.set(false)) />
            </Dialog>
            <Transition fallback=move || view! { <Skeleton lines=4 label=Signal::derive(move || t_string!(i18n, admin.loading).to_owned()) /> }>
                {move || Suspend::new(async move {
                    match lines.await {
                        Ok(lines) if lines.is_empty() => view! {
                            <EmptyState
                                title=Signal::derive(move || t_string!(i18n, admin.sections.articles).to_owned())
                                body=Signal::derive(move || t_string!(i18n, writing.empty).to_owned())
                            >
                                <button class="btn" type="button" on:click=move |_| creating.set(true)>
                                    {move || t_string!(i18n, writing.new_article)}
                                </button>
                            </EmptyState>
                        }.into_any(),
                        Ok(lines) => view! { <ArticleTable lines /> }.into_any(),
                        Err(_) => view! {
                            <p class="hint" role="alert">{move || t_string!(i18n, writing.unavailable)}</p>
                        }.into_any(),
                    }
                })}
            </Transition>
        </Workshop>
    }
}

#[component]
fn ArticleTable(lines: Vec<ArticleLineView>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="card">
            <table class="schedule">
                <thead>
                    <tr>
                        <th scope="col">{move || t_string!(i18n, writing.column_title)}</th>
                        <th scope="col">{move || t_string!(i18n, writing.column_languages)}</th>
                        <th scope="col" class="hide-sm">{move || t_string!(i18n, writing.column_written)}</th>
                    </tr>
                </thead>
                <tbody>
                    {lines.into_iter().map(|line| view! { <ArticleRowLine line /> }).collect_view()}
                </tbody>
            </table>
        </div>
    }
}

#[component]
fn ArticleRowLine(line: ArticleLineView) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let ArticleLineView {
        id,
        title,
        languages,
        written,
        featured,
    } = line;
    let edit = move || Detail::AdminArticle.path(i18n.get_locale(), &id);
    let pills = languages
        .into_iter()
        .map(|(code, state)| {
            view! {
                <span class="article-language">
                    <span class="t-mono">{code.to_uppercase()}</span>
                    {move || {
                        let locale = i18n.get_locale();
                        let (label, class) = standing(locale, state);
                        view! {
                            <span class=format!("pill {class}") title=language_name(locale, &code)>
                                {label}
                            </span>
                        }
                    }}
                </span>
            }
        })
        .collect_view();
    view! {
        <tr>
            <td class="lead">
                <a class="t-title pencil" href=edit>{title}</a>
                {featured.then(|| view! { <span class="t-sub">{move || t_string!(i18n, writing.featured)}</span> })}
            </td>
            <td class="nw">{pills}</td>
            <td class="hide-sm">
                <time class="t-mono" datetime=written.iso()>
                    {move || {
                        let hydrated = hydrated.get();
                        written
                            .shown(hydrated)
                            .day
                            .relative(Moment::now().shown(hydrated).day, i18n.get_locale())
                    }}
                </time>
            </td>
        </tr>
    }
}
