use leptos::prelude::*;
use leptos::task::spawn_local;

use super::desk::{BoardDesk, Draft};
use crate::features::clients::{Column, TaskView};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Alert, Assurance, ConfirmDialog, Dialog, Select};

/// The form of a task, new or not, and the question before it is deleted.
#[component]
pub(super) fn TaskDialog(desk: BoardDesk) -> impl IntoView {
    let i18n = use_i18n();
    let removing = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let is_new = move || desk.draft.with(Draft::is_new);
    let remove = Callback::new(move |()| {
        let task = desk.draft.with_untracked(|draft| draft.task.id.clone());
        spawn_local(async move {
            match desk.remove(task).await {
                Ok(()) => {
                    desk.writing.try_set(false);
                }
                Err(error) => {
                    refused.try_set(Some(error.message(i18n.get_locale_untracked())));
                }
            }
        });
    });
    view! {
        <Dialog
            open=desk.writing
            id="task"
            title=Signal::derive(move || {
                if is_new() { t_string!(i18n, board.new_task) } else { t_string!(i18n, board.edit_task) }
                    .to_owned()
            })
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <TaskForm desk refused removing />
        </Dialog>
        <ConfirmDialog
            open=removing
            id="remove-task"
            title=Signal::derive(move || {
                let title = desk.draft.with(|draft| draft.task.title.clone());
                t_string!(i18n, board.remove_title, title = title).to_string()
            })
            lead=Signal::derive(move || t_string!(i18n, board.remove_lead).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, board.remove).to_owned())
            assurance=Signal::stored(Assurance::Answer)
            danger=true
            confirmed=remove
        />
    }
}

#[component]
fn TaskForm(
    desk: BoardDesk,
    refused: RwSignal<Option<String>>,
    removing: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let draft = desk.draft.get_untracked();
    let is_new = draft.is_new();
    let id = StoredValue::new(draft.task.id);
    let title = RwSignal::new(draft.task.title);
    let note = RwSignal::new(draft.task.note);
    let column = RwSignal::new(draft.column.code().to_owned());
    let pending = RwSignal::new(false);
    refused.set(None);
    let columns = Signal::derive(move || {
        Column::ALL
            .into_iter()
            .map(|column| {
                (
                    column.code().to_owned(),
                    column.label(i18n.get_locale()).to_owned(),
                )
            })
            .collect()
    });
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        pending.set(true);
        refused.set(None);
        let draft = Draft {
            task: TaskView {
                id: id.get_value(),
                title: title.get_untracked(),
                note: note.get_untracked(),
            },
            column: column
                .with_untracked(|code| Column::named(code))
                .unwrap_or_default(),
        };
        spawn_local(async move {
            let kept = desk.keep(draft).await;
            pending.try_set(false);

            match kept {
                Ok(()) => {
                    desk.writing.try_set(false);
                }
                Err(error) => {
                    refused.try_set(Some(error.message(i18n.get_locale_untracked())));
                }
            }
        });
    };
    view! {
        <form class="modal-form" on:submit=send>
            <div class="field">
                <label for="task-name">{move || t_string!(i18n, board.title)}</label>
                <input
                    id="task-name"
                    type="text"
                    maxlength="160"
                    required
                    autofocus
                    autocomplete="off"
                    prop:value=move || title.get()
                    on:input=move |event| title.set(event_target_value(&event))
                />
            </div>
            <div class="field">
                <label for="task-note">{move || t_string!(i18n, board.note)}</label>
                <textarea
                    id="task-note"
                    rows="4"
                    maxlength="4000"
                    prop:value=move || note.get()
                    on:input=move |event| note.set(event_target_value(&event))
                ></textarea>
            </div>
            <div class="field">
                <span class="field-label" id="task-column-label">{move || t_string!(i18n, board.column)}</span>
                <Select id="task-column" value=column options=columns />
            </div>
            <Alert message=refused />
            <footer class="modal-foot">
                {(!is_new)
                    .then(|| view! {
                        <button
                            class="btn btn-line danger"
                            type="button"
                            aria-haspopup="dialog"
                            on:click=move |_| removing.set(true)
                        >
                            {move || t_string!(i18n, board.remove)}
                        </button>
                    })}
                <button class="btn btn-line" type="button" on:click=move |_| desk.writing.set(false)>
                    {move || t_string!(i18n, admin.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || pending.get()>
                    {move || t_string!(i18n, board.save)}
                </button>
            </footer>
        </form>
    }
}
