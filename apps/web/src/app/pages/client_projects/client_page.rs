use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use super::answer::AnswerCard;
use super::history::History;
use super::phase_line::PhaseLine;
use crate::app::layout::Desk;
use crate::app::routes::Page;
use crate::features::clients::{ProjectView, Stage, fetch_project};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Card, PageHead, ToastShelf, Toaster};

/// `/{lang}/client-space/{id}`: a project, for the organisation it is done
/// for.
#[component]
pub(crate) fn ClientProjectPage() -> impl IntoView {
    let i18n = use_i18n();
    Toaster::provide();
    let params = use_params_map();
    let project = Resource::new(
        move || params.read().get("slug").unwrap_or_default(),
        fetch_project,
    );
    let changed = Callback::new(move |()| project.refetch());

    view! {
        <Desk
            title=|locale, name| td_string!(locale, client_projects.title, name = name).to_string()
            sheet=|locale| td_string!(locale, client_space.sheet)
        >
            <a class="back-link" href=move || Page::ClientSpace.path(i18n.get_locale())>
                {move || t_string!(i18n, client_projects.back_to_space)}
            </a>
            <Transition>
                {move || Suspend::new(async move {
                    match project.await {
                        Ok(project) => view! { <Sheet project changed /> }.into_any(),
                        Err(error) => {
                            view! {
                                <p class="failure" role="alert">{move || error.message(i18n.get_locale())}</p>
                            }
                                .into_any()
                        }
                    }
                })}
            </Transition>
            <ToastShelf
                undo_label=Signal::derive(move || t_string!(i18n, admin.undo).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
            />
        </Desk>
    }
}

#[component]
fn Sheet(project: ProjectView, changed: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let stage = project.stage;
    let name = project.name.clone();

    let answer = match stage {
        Stage::Submitted(phase) => {
            let project = project.clone();
            Some(view! { <AnswerCard project phase changed /> })
        }
        _ => None,
    };

    view! {
        <PageHead
            title=Signal::derive(move || name.clone())
            told=Signal::derive(move || stage.told(i18n.get_locale()))
        />
        {project.summary.map(|summary| view! { <p class="request-need">{summary}</p> })}
        {answer}
        <Card heading=|locale| td_string!(locale, client_projects.line)>
            <PhaseLine phases=project.phases />
        </Card>
        <History events=project.history />
    }
}
