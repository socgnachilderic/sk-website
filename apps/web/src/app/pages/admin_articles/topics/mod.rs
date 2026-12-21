//! The topics articles are filed under: named in each language, renamed,
//! removed. Their slug comes from the English name and never changes, so
//! readers' filtered addresses keep working.

mod form;
mod table;

use leptos::prelude::*;
use leptos_icons::Icon;

use self::form::TopicForm;
use self::table::TopicTable;
use super::tabs::{ArticleTab, ArticleTabs};
use crate::app::layout::{Section, Workshop};
use crate::features::blog::{OwnerTopicView, list_owner_topics};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Dialog, PageHead};

/// `/{lang}/admin/topics`.
#[component]
pub(crate) fn AdminTopicsPage() -> impl IntoView {
    let i18n = use_i18n();
    let topics = Resource::new(|| (), |()| list_owner_topics());
    let changed = Callback::new(move |()| topics.refetch());
    let open = RwSignal::new(false);
    // The topic being renamed; `None` names a new one.
    let editing = RwSignal::new(None::<OwnerTopicView>);
    let start = Callback::new(move |topic: Option<OwnerTopicView>| {
        editing.set(topic);
        open.set(true);
    });
    let title = Signal::derive(move || {
        if editing.with(Option::is_some) {
            t_string!(i18n, filing.rename_topic).to_owned()
        } else {
            t_string!(i18n, filing.new_topic).to_owned()
        }
    });

    view! {
        <Workshop
            section=Section::Articles
            leaf=ArticleTab::Topics.label()
            title=|locale, name| td_string!(locale, filing.topics_title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.articles).to_owned())
                lead=|locale| td_string!(locale, filing.topics_lead)
            >
                <button class="btn" type="button" aria-haspopup="dialog" on:click=move |_| start.run(None)>
                    <Icon icon=icondata_lu::LuPlus />
                    {move || t_string!(i18n, filing.new_topic)}
                </button>
            </PageHead>
            <ArticleTabs current=ArticleTab::Topics />
            <Dialog
                open
                id="topic-form"
                title
                close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
            >
                {move || {
                    // Drawn anew for each topic, so its fields start from it.
                    let topic = editing.get();
                    view! { <TopicForm topic close=Callback::new(move |()| open.set(false)) changed /> }
                }}
            </Dialog>
            <TopicTable topics start changed />
        </Workshop>
    }
}
