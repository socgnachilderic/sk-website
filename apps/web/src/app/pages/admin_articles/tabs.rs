use leptos::prelude::*;

use crate::app::routes::Page;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Tab, Tabs};

/// The two views of the articles: the articles themselves, and the topics
/// they are filed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArticleTab {
    Articles,
    Topics,
}

impl ArticleTab {
    pub(crate) fn label(self) -> Signal<String> {
        let i18n = use_i18n();
        match self {
            Self::Articles => {
                Signal::derive(move || t_string!(i18n, filing.articles_tab).to_owned())
            }
            Self::Topics => Signal::derive(move || t_string!(i18n, filing.topics_tab).to_owned()),
        }
    }

    fn page(self) -> Page {
        match self {
            Self::Articles => Page::AdminArticles,
            Self::Topics => Page::AdminTopics,
        }
    }
}

/// The tabs of the articles, under the page's heading.
#[component]
pub(crate) fn ArticleTabs(current: ArticleTab) -> impl IntoView {
    let i18n = use_i18n();
    let tabs = [ArticleTab::Articles, ArticleTab::Topics]
        .into_iter()
        .map(|tab| Tab {
            href: Signal::derive(move || tab.page().path(i18n.get_locale()).to_owned()),
            label: tab.label(),
            count: Signal::stored(None),
            current: tab == current,
        })
        .collect();
    view! { <Tabs label=move || t_string!(i18n, filing.tabs_label).to_owned() tabs /> }
}
