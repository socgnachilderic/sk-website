use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use crate::app::routes::Detail;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Tab, Tabs};

/// What a project's page shows, named in its address.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum View {
    /// Its phases and its history.
    #[default]
    Follow,
    Messages,
    /// The owner's board.
    Tasks,
}

impl View {
    /// `?view=…`; nothing for the first view.
    fn code(self) -> Option<&'static str> {
        match self {
            Self::Follow => None,
            Self::Messages => Some("messages"),
            Self::Tasks => Some("tasks"),
        }
    }

    /// The view the address asks for, among those this side has.
    pub(super) fn asked(side: &'static [Self]) -> Memo<Self> {
        let query = use_query_map();
        Memo::new(move |_| {
            let asked = query.read().get("view");
            side.iter()
                .copied()
                .find(|view| view.code() == asked.as_deref())
                .unwrap_or_default()
        })
    }
}

/// The views of a project, each with its own address.
#[component]
pub(super) fn Views(
    project: String,
    /// The page they are views of.
    page: Detail,
    side: &'static [View],
    shown: View,
    /// The messages the reader has not read.
    unread: usize,
) -> impl IntoView {
    let i18n = use_i18n();
    let path = Signal::derive(move || page.path(i18n.get_locale(), &project));
    let tabs = side
        .iter()
        .map(|&view| {
            // Opened, the thread is read.
            let waits = view == View::Messages && shown != view && unread > 0;
            Tab {
                href: Signal::derive(move || match view.code() {
                    Some(code) => format!("{}?view={code}", path.get()),
                    None => path.get(),
                }),
                label: Signal::derive(move || {
                    match view {
                        View::Follow => t_string!(i18n, board.follow),
                        View::Messages => t_string!(i18n, messages.heading),
                        View::Tasks => t_string!(i18n, board.tasks),
                    }
                    .to_owned()
                }),
                count: Signal::stored(waits.then_some(unread)),
                current: view == shown,
            }
        })
        .collect::<Vec<_>>();
    view! { <Tabs label=Signal::derive(move || t_string!(i18n, board.views).to_owned()) tabs /> }
}
