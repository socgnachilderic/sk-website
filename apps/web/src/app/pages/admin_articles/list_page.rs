use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::hooks::use_query_map;

use super::article_table::ArticleTable;
use super::new_form::NewArticleForm;
use super::tabs::{ArticleTab, ArticleTabs};
use crate::app::layout::{Section, Workshop};
use crate::app::pages::lists::ListAddress;
use crate::features::blog::{ARTICLE_LIST, Form, list_article_lines};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Dialog, PageHead};

/// The owner's articles in a table they filter, sort and page; the page's
/// action opens the form that starts a new one.
#[component]
pub(crate) fn AdminArticlesPage() -> impl IntoView {
    view! { <WritingsDesk form=Form::Article /> }
}

/// The owner's workshops, kept like the articles.
#[component]
pub(crate) fn AdminWorkshopsPage() -> impl IntoView {
    view! { <WritingsDesk form=Form::Workshop /> }
}

#[component]
fn WritingsDesk(form: Form) -> impl IntoView {
    let i18n = use_i18n();
    let address = ListAddress::new(ARTICLE_LIST);
    let lines = Resource::new(
        move || (i18n.get_locale(), address.query.get()),
        move |(lang, query)| list_article_lines(lang, form, query),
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
            title=form.desk_title()
        >
            <PageHead
                title=Signal::derive(move || form.many(i18n.get_locale()).to_owned())
                lead=form.lead()
            >
                <button class="btn" type="button" aria-haspopup="dialog" on:click=move |_| creating.set(true)>
                    <Icon icon=icondata_lu::LuPlus />
                    {move || form.start(i18n.get_locale())}
                </button>
            </PageHead>
            <ArticleTabs current=ArticleTab::from(form) />
            <Dialog
                open=creating
                id="new-article"
                title=Signal::derive(move || form.start(i18n.get_locale()).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
            >
                <NewArticleForm form close=Callback::new(move |()| creating.set(false)) />
            </Dialog>
            <ArticleTable form lines address changed creating />
        </Workshop>
    }
}
