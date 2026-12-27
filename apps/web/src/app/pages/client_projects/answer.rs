use leptos::prelude::*;

use super::deliverables::Deliverables;
use super::doing::Doing;
use crate::features::clients::{AnswerEntry, Phase, ProjectView, answer_phase};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Assurance, Card, ConfirmDialog, Dialog};
use crate::shared::hydration::use_hydrated;

/// The deliverables waiting for the client, and their two answers.
#[component]
pub(super) fn AnswerCard(
    project: ProjectView,
    phase: Phase,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let doing = Doing::new(changed);
    let approving = RwSignal::new(false);
    let asking = RwSignal::new(false);
    let seen = project.history.len();
    let id = StoredValue::new(project.id);
    let approve = Callback::new(move |()| {
        doing.send(
            approving,
            t_string!(i18n, client_projects.approved_toast),
            answer_phase(id.get_value(), AnswerEntry::Approve, seen),
        );
    });
    let ask = Callback::new(move |note: String| {
        doing.send(
            asking,
            t_string!(i18n, client_projects.asked_toast),
            answer_phase(id.get_value(), AnswerEntry::AskChanges(note), seen),
        );
    });

    view! {
        <Card heading=|locale| td_string!(locale, client_projects.to_approve)>
            <p>
                {move || {
                    let phase = phase.label(i18n.get_locale());
                    t_string!(i18n, client_projects.to_approve_body, phase = phase).to_string()
                }}
            </p>
            <Deliverables deliverables=project.deliverables />
            <div class="actions">
                <button
                    class="btn"
                    type="button"
                    aria-haspopup="dialog"
                    disabled=move || doing.pending.get() || !hydrated.get()
                    on:click=move |_| approving.set(true)
                >
                    {move || t_string!(i18n, client_projects.approve)}
                </button>
                <button
                    class="btn btn-line"
                    type="button"
                    aria-haspopup="dialog"
                    disabled=move || doing.pending.get() || !hydrated.get()
                    on:click=move |_| asking.set(true)
                >
                    {move || t_string!(i18n, client_projects.ask_changes)}
                </button>
            </div>
        </Card>
        <ConfirmDialog
            open=approving
            id="approve-phase"
            title=Signal::derive(move || {
                let phase = phase.label(i18n.get_locale());
                t_string!(i18n, client_projects.approve_title, phase = phase).to_string()
            })
            lead=Signal::derive(move || t_string!(i18n, client_projects.approve_lead).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, client_projects.approve).to_owned())
            assurance=Signal::stored(Assurance::Answer)
            confirmed=approve
        />
        <Dialog
            open=asking
            id="ask-changes"
            title=Signal::derive(move || t_string!(i18n, client_projects.ask_changes).to_owned())
            lead=Signal::derive(move || t_string!(i18n, client_projects.ask_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <NoteForm
                open=asking
                doing
                id="changes-note"
                label=Signal::derive(move || t_string!(i18n, client_projects.changes).to_owned())
                send=Signal::derive(move || t_string!(i18n, client_projects.send).to_owned())
                required=true
                write=ask
            />
        </Dialog>
    }
}

/// A word in a window: a text, and the button that sends it.
#[component]
pub(super) fn NoteForm(
    open: RwSignal<bool>,
    doing: Doing,
    id: &'static str,
    label: Signal<String>,
    send: Signal<String>,
    #[prop(optional)] required: bool,
    #[prop(optional)] danger: bool,
    write: Callback<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let note = RwSignal::new(String::new());
    view! {
        <form
            class="modal-form"
            on:submit=move |event| {
                event.prevent_default();
                write.run(note.get_untracked());
            }
        >
            <div class="field">
                <label for=id>{label}</label>
                <textarea
                    id=id
                    rows="5"
                    maxlength="4000"
                    required=required
                    prop:value=move || note.get()
                    on:input=move |event| note.set(event_target_value(&event))
                ></textarea>
            </div>
            <Alert message=doing.refused />
            <footer class="modal-foot">
                <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                    {move || t_string!(i18n, admin.cancel)}
                </button>
                <button class="btn" class:danger=danger type="submit" disabled=move || doing.pending.get()>
                    {send}
                </button>
            </footer>
        </form>
    }
}
