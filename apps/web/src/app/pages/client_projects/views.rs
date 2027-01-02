use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use serde::{Deserialize, Serialize};

use super::board::Board;
use super::documents::Documents;
use super::feedback::Feedback;
use super::thread::Thread;
use crate::app::routes::Detail;
use crate::features::clients::{
    BoardView, DocumentView, FeedbackDeskView, ThreadView, fetch_board, fetch_documents,
    fetch_feedback, fetch_thread,
};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Tab, Tabs};
use crate::shared::error::AppError;

/// What a project's page shows, named in its address.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum View {
    /// Its phases and its history.
    #[default]
    Follow,
    Messages,
    Documents,
    /// What the client says of the collaboration.
    Feedback,
    /// The owner's board.
    Tasks,
}

impl View {
    /// `?view=…`; nothing for the first view.
    fn code(self) -> Option<&'static str> {
        match self {
            Self::Follow => None,
            Self::Messages => Some("messages"),
            Self::Documents => Some("documents"),
            Self::Feedback => Some("feedback"),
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

/// What a view shows beyond the project itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Shown {
    Follow,
    Thread(ThreadView),
    Documents(Vec<DocumentView>),
    Feedback(FeedbackDeskView),
    Tasks(BoardView),
}

impl Shown {
    /// What `view` shows of the project `id`.
    pub(super) async fn fetch(view: View, id: &str) -> Result<Self, AppError> {
        let id = id.to_owned();
        Ok(match view {
            View::Follow => Self::Follow,
            View::Messages => Self::Thread(fetch_thread(id, None).await?),
            View::Documents => Self::Documents(fetch_documents(id).await?),
            View::Feedback => Self::Feedback(fetch_feedback(id).await?),
            View::Tasks => Self::Tasks(fetch_board(id).await?),
        })
    }

    pub(super) fn view(&self) -> View {
        match self {
            Self::Follow => View::Follow,
            Self::Thread(_) => View::Messages,
            Self::Documents(_) => View::Documents,
            Self::Feedback(_) => View::Feedback,
            Self::Tasks(_) => View::Tasks,
        }
    }

    /// The view drawn; `None` for the first one, which each side draws its
    /// own way.
    pub(super) fn draw(self, project: &str, changed: Callback<()>) -> Option<AnyView> {
        let project = project.to_owned();
        Some(match self {
            Self::Follow => return None,
            Self::Thread(thread) => view! { <Thread project thread /> }.into_any(),
            Self::Documents(documents) => {
                view! { <Documents project documents changed /> }.into_any()
            }
            Self::Feedback(desk) => view! { <Feedback project desk changed /> }.into_any(),
            Self::Tasks(board) => view! { <Board project board /> }.into_any(),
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
                        View::Documents => t_string!(i18n, documents.heading),
                        View::Feedback => t_string!(i18n, feedback.heading),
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
