use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::hooks::use_query_map;

use super::article_table::ArticleTable;
use super::new_form::NewArticleForm;
use super::tabs::{ArticleTab, ArticleTabs};
use crate::app::layout::{Section, Workshop};
use crate::app::pages::lists::ListAddress;
use crate::features::blog::{ARTICLE_LIST, list_article_lines};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Dialog, PageHead};

/// The owner's articles in a table they filter, sort and page; the page's
/// action opens the form that starts a new one.
#[component]
pub(crate) fn AdminArticlesPage() -> impl IntoView {
    let i18n = use_i18n();
    let address = ListAddress::new(ARTICLE_LIST);
    let lines = Resource::new(
        move || (i18n.get_locale(), address.query.get()),
        |(lang, query)| list_article_lines(lang.code().to_owned(), query),
    );
    let changed = Callback::new(move |()| lines.refetch());
    let creating = RwSignal::new(false);
    // `?new=1`, from the command palette, opens the form.
    let query = use_query_map();
    Effect::new(move |_| {
        if query.read().get("new").is_some() {
            creating.set(true);
        }
    });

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
            <ArticleTabs current=ArticleTab::Articles />
            <Dialog
                open=creating
                id="new-article"
                title=Signal::derive(move || t_string!(i18n, writing.new_article).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
            >
                <NewArticleForm close=Callback::new(move |()| creating.set(false)) />
            </Dialog>
            <ArticleTable lines address changed creating />
        </Workshop>
    }
}
