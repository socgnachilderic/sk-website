//! The editor of one article, one language at a time: its title, summary
//! and text written in place, on a sheet that looks like the published
//! page; a tab per language, the other one to add; where publishing
//! stands, and the buttons that change it; and, in a side panel, its
//! topics and whether the home page puts it forward. It saves by itself.

mod autosave;
mod desk;
mod filing;
mod publish_bar;
mod shelf_notice;

use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};

use self::desk::ArticleDesk;
use self::shelf_notice::ShelfNotice;
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Page;
use crate::features::blog::{fetch_article_editor, list_owner_topics};
use crate::features::shelf::ShelfPlace;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

#[component]
pub(crate) fn ArticleEditorPage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let query = use_query_map();
    // Read again with each language: the other one may have been saved.
    let editor = Resource::new(
        move || {
            (
                params.read().get("slug").unwrap_or_default(),
                query.read().get("language"),
            )
        },
        |(id, _)| fetch_article_editor(id),
    );
    let topics = Resource::new(|| (), |()| list_owner_topics());
    let leaf = RwSignal::new(String::new());
    let changed = Callback::new(move |()| editor.refetch());

    view! {
        <Workshop
            section=Section::Articles
            title=|locale, name| td_string!(locale, writing.title, name = name).to_string()
            leaf=leaf
            wide=true
        >
            <Transition>
                {move || Suspend::new(async move {
                    let language = query.read_untracked().get("language").and_then(|code| code.parse().ok());
                    let topics = topics.await;

                    let view = match editor.await {
                        Ok(Some(article)) if article.place == ShelfPlace::Trashed => {
                            let form = article.form;
                            let title = article.versions.first().map(|version| version.title.clone()).unwrap_or_default();
                            view! {
                                <PageHead title=Signal::derive(move || title.clone()) />
                                <ShelfNotice id=article.id place=article.place changed />
                                <a class="more-link" href=move || form.desk().path(i18n.get_locale())>
                                    {move || form.all(i18n.get_locale())}
                                </a>
                            }
                                .into_any()
                        }
                        Ok(Some(article)) => view! {
                            <ShelfNotice id=article.id.clone() place=article.place changed />
                            <ArticleDesk article topics language leaf />
                        }
                            .into_any(),
                        Ok(None) => view! {
                            <PageHead title=Signal::derive(move || t_string!(i18n, writing.not_found).to_owned()) />
                            <a class="more-link" href=move || Page::AdminArticles.path(i18n.get_locale())>
                                {move || t_string!(i18n, writing.back)}
                            </a>
                        }
                        .into_any(),
                        Err(_) => view! {
                            <p class="hint" role="alert">{move || t_string!(i18n, writing.unavailable)}</p>
                        }
                        .into_any(),
                    };

                    Some(view)
                })}
            </Transition>
        </Workshop>
    }
}
