use leptos::prelude::*;

use super::doing::Doing;
use crate::app::pages::entry::{Entry, EntryField, Form, at};
use crate::features::clients::{Phase, ProjectEntry, open_project, rename_project};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Dialog, Drawer, Select};

/// Opening a project for an organisation, page-wide: `into` names it.
#[component]
pub(crate) fn OpenProjectPanel(
    open: RwSignal<bool>,
    into: RwSignal<Option<String>>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Drawer
            open
            id="open-project"
            title=Signal::derive(move || t_string!(i18n, client_projects.open).to_owned())
            lead=Signal::derive(move || t_string!(i18n, client_projects.open_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            // Drawn anew at each opening, so its fields start blank.
            {move || {
                open.get()
                    .then(|| into.get_untracked())
                    .flatten()
                    .map(|organisation| view! { <OpenForm organisation open changed /> })
            }}
        </Drawer>
    }
}

#[component]
fn OpenForm(organisation: String, open: RwSignal<bool>, changed: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let doing = Doing::new(changed);
    let form = Form::new(ProjectEntry::default(), i18n.get_locale_untracked());
    let phase = RwSignal::new(Phase::default().code().to_owned());
    let organisation = StoredValue::new(organisation);
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let entry = ProjectEntry {
            phase: phase
                .with_untracked(|code| Phase::named(code))
                .unwrap_or_default(),
            ..form.values.get_untracked()
        };
        doing.send(
            open,
            t_string!(i18n, client_projects.opened_toast),
            async move {
                open_project(organisation.get_value(), entry)
                    .await
                    .map(|_| ())
            },
        );
    };
    view! {
        <form on:submit=send>
            <ProjectFields form id="new-project" />
            <PhaseChoice
                id="first-phase"
                label=Signal::derive(move || t_string!(i18n, client_projects.first_phase).to_owned())
                value=phase
            />
            <Alert message=doing.refused />
            <footer class="side-panel-foot">
                <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                    {move || t_string!(i18n, entry.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || doing.pending.get()>
                    {move || t_string!(i18n, client_projects.open)}
                </button>
            </footer>
        </form>
    }
}

#[component]
fn ProjectFields(form: Form<ProjectEntry>, id: &'static str) -> impl IntoView {
    view! {
        <EntryField
            form
            id=format!("{id}-name")
            label=|locale| td_string!(locale, client_projects.name)
            place=at(|entry: &mut ProjectEntry, _| &mut entry.name)
            required=true
        />
        <EntryField
            form
            id=format!("{id}-summary")
            label=|locale| td_string!(locale, client_projects.summary)
            place=at(|entry: &mut ProjectEntry, _| &mut entry.summary)
            kind=Entry::Text(4)
            hint=|locale| td_string!(locale, client_projects.summary_hint)
        />
    }
}

/// Which phase, among all of them: the work may skip some.
#[component]
pub(super) fn PhaseChoice(
    id: &'static str,
    label: Signal<String>,
    value: RwSignal<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let options = Signal::derive(move || {
        Phase::ALL
            .into_iter()
            .map(|phase| {
                (
                    phase.code().to_owned(),
                    phase.label(i18n.get_locale()).to_owned(),
                )
            })
            .collect()
    });
    view! {
        <div class="field">
            <span class="field-label" id=format!("{id}-label")>{label}</span>
            <Select id value options />
        </div>
    }
}

/// Naming the project otherwise.
#[component]
pub(super) fn RenameDialog(
    open: RwSignal<bool>,
    project: String,
    entry: ProjectEntry,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let held = StoredValue::new((project, entry));
    view! {
        <Dialog
            open
            id="rename-project"
            title=Signal::derive(move || t_string!(i18n, client_projects.rename).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            {move || {
                let (project, entry) = held.get_value();
                view! { <RenameForm open project entry changed /> }
            }}
        </Dialog>
    }
}

#[component]
fn RenameForm(
    open: RwSignal<bool>,
    project: String,
    entry: ProjectEntry,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let doing = Doing::new(changed);
    let form = Form::new(entry, i18n.get_locale_untracked());
    let project = StoredValue::new(project);
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let ProjectEntry { name, summary, .. } = form.values.get_untracked();
        doing.send(
            open,
            t_string!(i18n, client_projects.renamed_toast),
            rename_project(project.get_value(), name, Some(summary)),
        );
    };
    view! {
        <form class="modal-form" on:submit=send>
            <ProjectFields form id="project" />
            <Alert message=doing.refused />
            <footer class="modal-foot">
                <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                    {move || t_string!(i18n, admin.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || doing.pending.get()>
                    {move || t_string!(i18n, client_projects.save)}
                </button>
            </footer>
        </form>
    }
}
