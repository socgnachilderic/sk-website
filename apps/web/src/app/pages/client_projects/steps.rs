use leptos::prelude::*;
use leptos_icons::Icon;

use super::answer::NoteForm;
use super::deliverables::Deliverables;
use super::doing::Doing;
use super::project_forms::PhaseChoice;
use crate::features::clients::{
    DeliverableEntry, Phase, ProjectView, Stage, StepEntry, move_project,
};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Assurance, Card, ConfirmDialog, Dialog, Drawer};
use crate::shared::hydration::use_hydrated;

/// What the owner is told of a stage: what to do, or who they wait for.
fn told(locale: Locale, stage: Stage) -> &'static str {
    match stage {
        Stage::Between => td_string!(locale, client_projects.next.between),
        Stage::Working(_) => td_string!(locale, client_projects.next.working),
        Stage::Submitted(_) => td_string!(locale, client_projects.next.submitted),
        Stage::Stopped => td_string!(locale, client_projects.next.stopped),
        Stage::Reviewing => td_string!(locale, client_projects.next.reviewing),
        Stage::Finished => td_string!(locale, client_projects.next.finished),
    }
}

/// The step that leads forward from a stage; none once all is done.
fn forward(locale: Locale, stage: Stage) -> Option<&'static str> {
    match stage {
        Stage::Between => Some(td_string!(locale, client_projects.start)),
        Stage::Working(_) => Some(td_string!(locale, client_projects.submit)),
        Stage::Submitted(_) => Some(td_string!(locale, client_projects.submit_again)),
        Stage::Stopped => Some(td_string!(locale, client_projects.resume)),
        Stage::Reviewing => Some(td_string!(locale, client_projects.conclude)),
        Stage::Finished => None,
    }
}

/// The window of the step forward: what it asks depends on the stage.
#[component]
fn StepWindow(
    open: RwSignal<bool>,
    doing: Doing,
    project: StoredValue<String>,
    stage: Stage,
    suggested: Phase,
    deliverables: Vec<DeliverableEntry>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();

    match stage {
        Stage::Between => view! { <StartDialog open project suggested changed /> }.into_any(),
        Stage::Working(_) | Stage::Submitted(_) => {
            view! { <SubmitPanel open project deliverables changed /> }.into_any()
        }
        Stage::Stopped => {
            let resume = Callback::new(move |()| {
                doing.send(
                    open,
                    t_string!(i18n, client_projects.resumed_toast),
                    move_project(project.get_value(), StepEntry::Resume),
                );
            });
            view! {
                <ConfirmDialog
                    open
                    id="resume-project"
                    title=Signal::derive(move || t_string!(i18n, client_projects.resume_title).to_owned())
                    lead=Signal::derive(move || t_string!(i18n, client_projects.resume_lead).to_owned())
                    confirm=Signal::derive(move || t_string!(i18n, client_projects.resume).to_owned())
                    assurance=Signal::stored(Assurance::Answer)
                    confirmed=resume
                />
            }
                .into_any()
        }
        Stage::Reviewing => view! { <ReviewPanel open project suggested changed /> }.into_any(),
        Stage::Finished => ().into_any(),
    }
}

/// What the owner may do next, from where the project stands.
#[component]
pub(super) fn StepsCard(project: ProjectView, changed: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let doing = Doing::new(changed);
    // One window for the step forward, one to stop.
    let ahead = RwSignal::new(false);
    let stopping = RwSignal::new(false);
    let ProjectView {
        id,
        stage,
        suggested,
        deliverables,
        ..
    } = project;
    let id = StoredValue::new(id);
    let handed_over = matches!(stage, Stage::Submitted(_)).then(|| deliverables.clone());
    let stop = Callback::new(move |reason: String| {
        doing.send(
            stopping,
            t_string!(i18n, client_projects.stopped_toast),
            move_project(id.get_value(), StepEntry::Stop(reason)),
        );
    });
    let stoppable = !matches!(stage, Stage::Stopped | Stage::Finished);

    view! {
        <Card heading=|locale| td_string!(locale, client_projects.next_step)>
            <p>{move || told(i18n.get_locale(), stage)}</p>
            {handed_over.map(|deliverables| view! { <Deliverables deliverables /> })}
            <div class="actions">
                {move || {
                    forward(i18n.get_locale(), stage)
                        .map(|label| view! {
                            <button
                                class="btn"
                                type="button"
                                aria-haspopup="dialog"
                                disabled=move || doing.pending.get() || !hydrated.get()
                                on:click=move |_| ahead.set(true)
                            >
                                {label}
                            </button>
                        })
                }}
                {stoppable
                    .then(|| view! {
                        <button
                            class="btn btn-line"
                            type="button"
                            aria-haspopup="dialog"
                            disabled=move || doing.pending.get() || !hydrated.get()
                            on:click=move |_| stopping.set(true)
                        >
                            {move || t_string!(i18n, client_projects.stop)}
                        </button>
                    })}
            </div>
        </Card>
        <StepWindow open=ahead doing project=id stage suggested deliverables changed />
        <Dialog
            open=stopping
            id="stop-project"
            title=Signal::derive(move || t_string!(i18n, client_projects.stop_title).to_owned())
            lead=Signal::derive(move || t_string!(i18n, client_projects.stop_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <NoteForm
                open=stopping
                doing
                id="stop-reason"
                label=Signal::derive(move || t_string!(i18n, client_projects.stop_reason).to_owned())
                send=Signal::derive(move || t_string!(i18n, client_projects.stop).to_owned())
                danger=true
                write=stop
            />
        </Dialog>
    }
}

/// Which phase begins now.
#[component]
fn StartDialog(
    open: RwSignal<bool>,
    project: StoredValue<String>,
    suggested: Phase,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let doing = Doing::new(changed);
    let phase = RwSignal::new(suggested.code().to_owned());
    let start = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let phase = phase
            .with_untracked(|code| Phase::named(code))
            .unwrap_or(suggested);
        doing.send(
            open,
            t_string!(i18n, client_projects.started_toast),
            move_project(project.get_value(), StepEntry::Start(phase)),
        );
    };
    view! {
        <Dialog
            open
            id="start-phase"
            title=Signal::derive(move || t_string!(i18n, client_projects.start).to_owned())
            lead=Signal::derive(move || t_string!(i18n, client_projects.start_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <form class="modal-form" on:submit=start>
                <PhaseChoice
                    id="next-phase"
                    label=Signal::derive(move || t_string!(i18n, client_projects.phase).to_owned())
                    value=phase
                />
                <Alert message=doing.refused />
                <footer class="modal-foot">
                    <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                        {move || t_string!(i18n, admin.cancel)}
                    </button>
                    <button class="btn" type="submit" disabled=move || doing.pending.get()>
                        {move || t_string!(i18n, client_projects.start)}
                    </button>
                </footer>
            </form>
        </Dialog>
    }
}

/// What the phase hands over: one line per deliverable, starting from what
/// was handed over last.
#[component]
fn SubmitPanel(
    open: RwSignal<bool>,
    project: StoredValue<String>,
    deliverables: Vec<DeliverableEntry>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let doing = Doing::new(changed);
    let lines = RwSignal::new(if deliverables.is_empty() {
        vec![DeliverableEntry::default()]
    } else {
        deliverables
    });
    let count = Memo::new(move |_| lines.with(Vec::len));
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        doing.send(
            open,
            t_string!(i18n, client_projects.submitted_toast),
            move_project(
                project.get_value(),
                StepEntry::Submit(lines.get_untracked()),
            ),
        );
    };
    view! {
        <Drawer
            open
            id="submit-phase"
            title=Signal::derive(move || t_string!(i18n, client_projects.submit).to_owned())
            lead=Signal::derive(move || t_string!(i18n, client_projects.submit_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <form on:submit=send>
                <fieldset class="angles">
                    <legend>{move || t_string!(i18n, client_projects.deliverables)}</legend>
                    <For each=move || 0..count.get() key=|at| *at let(at)>
                        <DeliverableFields lines at />
                    </For>
                    <button
                        class="btn btn-line"
                        type="button"
                        on:click=move |_| lines.update(|lines| lines.push(DeliverableEntry::default()))
                    >
                        <Icon icon=icondata_lu::LuPlus />
                        {move || t_string!(i18n, client_projects.add_deliverable)}
                    </button>
                </fieldset>
                <Alert message=doing.refused />
                <footer class="side-panel-foot">
                    <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                        {move || t_string!(i18n, entry.cancel)}
                    </button>
                    <button class="btn" type="submit" disabled=move || doing.pending.get()>
                        {move || t_string!(i18n, client_projects.submit)}
                    </button>
                </footer>
            </form>
        </Drawer>
    }
}

#[component]
fn DeliverableFields(lines: RwSignal<Vec<DeliverableEntry>>, at: usize) -> impl IntoView {
    let i18n = use_i18n();
    let read = move |field: fn(&DeliverableEntry) -> &String| {
        move || lines.with(|lines| lines.get(at).map(field).cloned().unwrap_or_default())
    };
    let write = move |field: fn(&mut DeliverableEntry) -> &mut String| {
        move |event: leptos::ev::Event| {
            lines.update(|lines| {
                if let Some(line) = lines.get_mut(at) {
                    *field(line) = event_target_value(&event);
                }
            });
        }
    };
    view! {
        <div class="angle">
            <div class="field">
                <label for=format!("deliverable-{at}")>
                    {move || t_string!(i18n, client_projects.deliverable)}
                </label>
                <input
                    id=format!("deliverable-{at}")
                    type="text"
                    maxlength="160"
                    required
                    autocomplete="off"
                    prop:value=read(|line| &line.title)
                    on:input=write(|line| &mut line.title)
                />
            </div>
            <div class="field">
                <label for=format!("deliverable-link-{at}")>
                    {move || t_string!(i18n, client_projects.link)}
                </label>
                <input
                    id=format!("deliverable-link-{at}")
                    type="url"
                    maxlength="500"
                    placeholder="https://"
                    autocomplete="off"
                    prop:value=read(|line| &line.link)
                    on:input=write(|line| &mut line.link)
                />
            </div>
            <Show when=move || { lines.with(|lines| lines.len() > 1) }>
                <button
                    class="more-link"
                    type="button"
                    on:click=move |_| lines.update(|lines| {
                        if at < lines.len() {
                            lines.remove(at);
                        }
                    })
                >
                    {move || t_string!(i18n, client_projects.remove_deliverable)}
                </button>
            </Show>
        </div>
    }
}

/// What the review found, and the phase the work goes on from.
#[component]
fn ReviewPanel(
    open: RwSignal<bool>,
    project: StoredValue<String>,
    suggested: Phase,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let doing = Doing::new(changed);
    let findings = RwSignal::new(String::new());
    let phase = RwSignal::new(suggested.code().to_owned());
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let step = StepEntry::Review {
            findings: findings.get_untracked(),
            phase: phase
                .with_untracked(|code| Phase::named(code))
                .unwrap_or(suggested),
        };
        doing.send(
            open,
            t_string!(i18n, client_projects.reviewed_toast),
            move_project(project.get_value(), step),
        );
    };
    view! {
        <Drawer
            open
            id="conclude-review"
            title=Signal::derive(move || t_string!(i18n, client_projects.conclude).to_owned())
            lead=Signal::derive(move || t_string!(i18n, client_projects.review_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <form on:submit=send>
                <div class="field">
                    <label for="findings">{move || t_string!(i18n, client_projects.findings)}</label>
                    <textarea
                        id="findings"
                        rows="8"
                        maxlength="4000"
                        required
                        prop:value=move || findings.get()
                        on:input=move |event| findings.set(event_target_value(&event))
                    ></textarea>
                </div>
                <PhaseChoice
                    id="resumed-phase"
                    label=Signal::derive(move || t_string!(i18n, client_projects.resumed_phase).to_owned())
                    value=phase
                />
                <Alert message=doing.refused />
                <footer class="side-panel-foot">
                    <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                        {move || t_string!(i18n, entry.cancel)}
                    </button>
                    <button class="btn" type="submit" disabled=move || doing.pending.get()>
                        {move || t_string!(i18n, client_projects.conclude)}
                    </button>
                </footer>
            </form>
        </Drawer>
    }
}
