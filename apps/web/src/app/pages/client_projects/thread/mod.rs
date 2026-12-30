//! The thread of a project: what the client and the owner write to each
//! other, the latest at the bottom, above the field that answers.

mod desk;
mod line;

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;

use self::desk::ThreadDesk;
use self::line::Line;
use crate::features::clients::ThreadView;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Alert, EmptyState};
use crate::shared::hydration::use_hydrated;
use crate::shared::leave_guard::{LeaveConfirm, LeaveGuard};

#[component]
pub(super) fn Thread(project: String, thread: ThreadView) -> impl IntoView {
    let i18n = use_i18n();
    let desk = ThreadDesk::new(project, thread);
    let is_empty = Memo::new(move |_| desk.thread.with(|thread| thread.messages.is_empty()));
    let more = Memo::new(move |_| desk.thread.with(|thread| thread.more));

    view! {
        <section class="card thread">
            <Show
                when=move || !is_empty.get()
                fallback=move || view! {
                    <EmptyState
                        title=Signal::derive(move || t_string!(i18n, messages.empty).to_owned())
                        body=Signal::derive(move || t_string!(i18n, messages.empty_body).to_owned())
                    >
                        ""
                    </EmptyState>
                }
            >
                // Laid from the bottom up, it opens on the latest messages
                // without a script.
                <div class="thread-view" tabindex="0" role="region" aria-label=move || t_string!(i18n, messages.label)>
                    <div>
                        <Show when=move || more.get()>
                            <button
                                class="btn btn-line thread-older"
                                type="button"
                                disabled=move || desk.reading.get()
                                on:click=move |_| desk.read_older()
                            >
                                {move || t_string!(i18n, messages.older)}
                            </button>
                        </Show>
                        <ol role="log">
                            <For each=move || desk.lines() key=Clone::clone let(line)>
                                <Line line />
                            </For>
                        </ol>
                    </div>
                </div>
            </Show>
            <Answer desk />
        </section>
    }
}

/// The field a message is written in: Ctrl or ⌘ and Enter send it.
#[component]
fn Answer(desk: ThreadDesk) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let is_blank = Memo::new(move |_| desk.draft.with(|draft| draft.trim().is_empty()));
    let guard = LeaveGuard::new(Signal::derive(move || !is_blank.get()));
    let send_with_keys = move |event: KeyboardEvent| {
        if event.key() == "Enter" && (event.ctrl_key() || event.meta_key()) {
            event.prevent_default();
            desk.send();
        }
    };

    view! {
        <form
            class="modal-form thread-answer"
            on:submit=move |event| {
                event.prevent_default();
                desk.send();
            }
        >
            <div class="field">
                <label for="message-text">{move || t_string!(i18n, messages.write)}</label>
                <textarea
                    id="message-text"
                    rows="3"
                    maxlength="5000"
                    aria-describedby="message-hint"
                    prop:value=move || desk.draft.get()
                    on:input=move |event| desk.draft.set(event_target_value(&event))
                    on:keydown=send_with_keys
                />
            </div>
            <Alert message=desk.refused />
            <div class="thread-send">
                <small class="hint" id="message-hint">{move || t_string!(i18n, messages.hint)}</small>
                <button
                    class="btn"
                    type="submit"
                    disabled=move || !hydrated.get() || desk.sending.get() || is_blank.get()
                >
                    {move || t_string!(i18n, messages.send)}
                </button>
            </div>
        </form>
        <LeaveConfirm guard />
    }
}
