use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_params_map, use_query_map};

use super::board::Board;
use super::doing::Doing;
use super::history::History;
use super::phase_line::PhaseLine;
use super::project_forms::RenameDialog;
use super::steps::StepsCard;
use crate::app::layout::{Section, Workshop};
use crate::app::routes::{Detail, Page};
use crate::features::clients::{
    BoardView, ProjectEntry, ProjectView, fetch_board, fetch_project, remove_project,
};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Assurance, Card, ConfirmDialog, PageHead, Tab, Tabs};
use crate::shared::error::AppError;
use crate::shared::hydration::use_hydrated;
use crate::shared::navigation::use_navigator;

/// The view of the address that shows the tasks.
const TASKS: &str = "tasks";

/// `/{lang}/admin/clients/{id}`: a project the owner leads, its phases or,
/// with `?view=tasks`, its board.
#[component]
pub(crate) fn AdminProjectPage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let query = use_query_map();
    let id = Memo::new(move |_| params.read().get("slug").unwrap_or_default());
    let tasks = Memo::new(move |_| query.read().get("view").as_deref() == Some(TASKS));
    let project = Resource::new(
        move || (id.get(), tasks.get()),
        async |(id, tasks)| {
            let board = if tasks {
                Some(fetch_board(id.clone()).await?)
            } else {
                None
            };

            Ok::<_, AppError>((fetch_project(id).await?, board))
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
                        Ok((project, board)) => view! { <Sheet project board changed /> }.into_any(),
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
fn Sheet(
    project: ProjectView,
    /// The tasks, when they are what is shown.
    board: Option<BoardView>,
    changed: Callback<()>,
) -> impl IntoView {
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

    let tasks = board.is_some();

    let shown = match board {
        Some(board) => view! { <Board project=id.clone() board /> }.into_any(),
        None => view! {
            {summary.map(|summary| view! { <p class="request-need">{summary}</p> })}
            <Card heading=|locale| td_string!(locale, client_projects.line)>
                <PhaseLine phases />
            </Card>
            <StepsCard project changed />
            <History events=history />
        }
        .into_any(),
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
        <Views project=id.clone() tasks />
        {shown}
        <RenameDialog open=renaming project=id entry changed />
        {remove}
    }
}

/// The two views of a project, each with its own address.
#[component]
fn Views(project: String, tasks: bool) -> impl IntoView {
    let i18n = use_i18n();
    let path = Signal::derive(move || Detail::AdminProject.path(i18n.get_locale(), &project));
    view! {
        <Tabs
            label=Signal::derive(move || t_string!(i18n, board.views).to_owned())
            tabs=vec![
                Tab {
                    href: path,
                    label: Signal::derive(move || t_string!(i18n, board.follow).to_owned()),
                    count: Signal::stored(None),
                    current: !tasks,
                },
                Tab {
                    href: Signal::derive(move || format!("{}?view={TASKS}", path.get())),
                    label: Signal::derive(move || t_string!(i18n, board.tasks).to_owned()),
                    count: Signal::stored(None),
                    current: tasks,
                },
            ]
        />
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
