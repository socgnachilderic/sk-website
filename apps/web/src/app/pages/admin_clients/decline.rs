use leptos::prelude::*;
use leptos::task::spawn_local;

use super::requests_page::Answering;
use crate::features::clients::decline_request;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Dialog, Toaster};

/// Declining: the prospect is told by email, with a word from the owner if
/// there is one, unless the message was not a real request.
#[component]
pub(super) fn DeclineDialog(answering: Answering) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Dialog
            open=answering.declining
            id="decline-request"
            title=Signal::derive(move || t_string!(i18n, clients.decline_title).to_owned())
            lead=Signal::derive(move || t_string!(i18n, clients.decline_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <DeclineForm answering />
        </Dialog>
    }
}

#[component]
fn DeclineForm(answering: Answering) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let tell = RwSignal::new(true);
    let note = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let decline = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();

        let Some(request) = answering.request.get_untracked() else {
            return;
        };

        pending.set(true);
        refused.set(None);
        spawn_local(async move {
            let locale = i18n.get_locale_untracked();
            let note = Some(note.get_untracked()).filter(|note| !note.trim().is_empty());
            let declined = decline_request(request.id, tell.get_untracked(), note).await;
            pending.try_set(false);

            match declined {
                Ok(()) => {
                    toaster.say(td_string!(locale, clients.declined).to_owned());
                    answering.declining.set(false);
                    answering.answered.run(());
                }
                Err(error) => {
                    refused.try_set(Some(error.message(locale)));
                }
            }
        });
    };
    view! {
        <form class="modal-form" on:submit=decline>
            <label class="choice-line">
                <input
                    type="checkbox"
                    prop:checked=tell
                    on:change=move |event| tell.set(event_target_checked(&event))
                />
                <span>{move || t_string!(i18n, clients.tell)}</span>
            </label>
            <Show when=move || tell.get()>
                <div class="field">
                    <label for="decline-note">{move || t_string!(i18n, clients.note)}</label>
                    <textarea
                        id="decline-note"
                        rows="4"
                        maxlength="2000"
                        prop:value=move || note.get()
                        on:input=move |event| note.set(event_target_value(&event))
                    ></textarea>
                    <p class="hint">{move || t_string!(i18n, clients.note_hint)}</p>
                </div>
            </Show>
            <Alert message=refused />
            <footer class="modal-foot">
                <button class="btn btn-line" type="button" on:click=move |_| answering.declining.set(false)>
                    {move || t_string!(i18n, admin.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || pending.get()>
                    {move || t_string!(i18n, clients.decline)}
                </button>
            </footer>
        </form>
    }
}
