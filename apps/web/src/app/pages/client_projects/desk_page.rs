use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::use_params_map;
use serde::{Deserialize, Serialize};

use super::board::Board;
use super::doing::Doing;
use super::history::History;
use super::phase_line::PhaseLine;
use super::project_forms::RenameDialog;
use super::steps::StepsCard;
use super::thread::Thread;
use super::views::{View, Views};
use crate::app::layout::{Section, Workshop};
use crate::app::routes::{Detail, Page};
use crate::features::clients::{
    BoardView, ProjectEntry, ProjectView, ThreadView, fetch_board, fetch_project, fetch_thread,
    remove_project,
};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Assurance, Card, ConfirmDialog, PageHead};
use crate::shared::error::AppError;
use crate::shared::hydration::use_hydrated;
use crate::shared::navigation::use_navigator;

/// What the owner's side shows of a project.
const SIDE: &[View] = &[View::Follow, View::Messages, View::Tasks];

/// What a view shows beyond the project itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Shown {
    Follow,
    Thread(ThreadView),
    Tasks(BoardView),
}

/// `/{lang}/admin/clients/{id}`: a project the owner leads: its phases or,
/// with `?view=…`, its messages or its board.
#[component]
pub(crate) fn AdminProjectPage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let id = Memo::new(move |_| params.read().get("slug").unwrap_or_default());
    let view = View::asked(SIDE);
    let project = Resource::new(
        move || (id.get(), view.get()),
        async |(id, view)| {
            let shown = match view {
                View::Follow => Shown::Follow,
                View::Messages => Shown::Thread(fetch_thread(id.clone(), None).await?),
                View::Tasks => Shown::Tasks(fetch_board(id.clone()).await?),
            };

            Ok::<_, AppError>((fetch_project(id).await?, shown))
        },
    );
    let changed = Callback::new(move |()| project.refetch());

    view! {
        <Workshop
            section=Section::Clients
            title=|locale, name| td_string!(locale, client_projects.title, name = name).to_string()
            wide=true
        >
            <Transition>
                {move || Suspend::new(async move {
                    match project.await {
                        Ok((project, shown)) => view! { <Sheet project shown changed /> }.into_any(),
                        Err(error) => {
                            view! {
                                <p class="failure" role="alert">{move || error.message(i18n.get_locale())}</p>
                            }
                                .into_any()
                        }
                    }
                })}
            </Transition>
        </Workshop>
    }
}

#[component]
fn Sheet(project: ProjectView, shown: Shown, changed: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let renaming = RwSignal::new(false);
    let removing = RwSignal::new(false);
    let ProjectView {
        id,
        organisation_name,
        name,
        summary,
        stage,
        removable,
        phases,
        history,
        unread,
        ..
    } = project.clone();
    let entry = ProjectEntry {
        name: name.clone(),
        summary: summary.clone().unwrap_or_default(),
        ..ProjectEntry::default()
    };
    let title = name.clone();
    let remove =
        removable.then(|| view! { <RemoveDialog open=removing project=id.clone() name /> });

    let (view, body) = match shown {
        Shown::Thread(thread) => (
            View::Messages,
            view! { <Thread project=id.clone() thread /> }.into_any(),
        ),
        Shown::Tasks(board) => (
            View::Tasks,
            view! { <Board project=id.clone() board /> }.into_any(),
        ),
        Shown::Follow => (
            View::Follow,
            view! {
                {summary.map(|summary| view! { <p class="request-need">{summary}</p> })}
                <Card heading=|locale| td_string!(locale, client_projects.line)>
                    <PhaseLine phases />
                </Card>
                <StepsCard project changed />
                <History events=history />
            }
            .into_any(),
        ),
    };

    view! {
        <PageHead
            title=Signal::derive(move || title.clone())
            told=Signal::derive(move || {
                format!("{organisation_name} · {}", stage.told(i18n.get_locale()))
            })
        >
            <a class="btn btn-line" href=move || Page::AdminClients.path(i18n.get_locale())>
                {move || t_string!(i18n, client_projects.back_to_clients)}
            </a>
            <button
                class="btn btn-line"
                type="button"
                aria-haspopup="dialog"
                disabled=move || !hydrated.get()
                on:click=move |_| renaming.set(true)
            >
                {move || t_string!(i18n, client_projects.rename)}
            </button>
            {removable
                .then(|| view! {
                    <button
                        class="btn btn-line danger"
                        type="button"
                        aria-haspopup="dialog"
                        disabled=move || !hydrated.get()
                        on:click=move |_| removing.set(true)
                    >
                        {move || t_string!(i18n, client_projects.remove)}
                    </button>
                })}
        </PageHead>
        <Views project=id.clone() page=Detail::AdminProject side=SIDE shown=view unread />
        {body}
        <RenameDialog open=renaming project=id entry changed />
        {remove}
    }
}

/// Removing a project opened by mistake: nothing brings it back, so its
/// name is typed.
#[component]
fn RemoveDialog(open: RwSignal<bool>, project: String, name: String) -> impl IntoView {
    let i18n = use_i18n();
    let navigate = use_navigator();
    let list = Page::AdminClients.path(i18n.get_locale_untracked());
    let doing = Doing::new(Callback::new(move |()| {
        navigate.go(&list, NavigateOptions::default());
    }));
    let project = StoredValue::new(project);
    let title = name.clone();
    let confirmed = Callback::new(move |()| {
        doing.send(
            open,
            t_string!(i18n, client_projects.removed_toast),
            remove_project(project.get_value()),
        );
    });
    view! {
        <ConfirmDialog
            open
            id="remove-project"
            title=Signal::derive(move || {
                t_string!(i18n, client_projects.remove_title, name = &title).to_string()
            })
            lead=Signal::derive(move || t_string!(i18n, client_projects.remove_lead).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, client_projects.remove).to_owned())
            assurance=Signal::stored(Assurance::Typed(name))
            danger=true
            confirmed
        />
    }
}
