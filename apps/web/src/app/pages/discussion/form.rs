use leptos::ev::KeyboardEvent;
use leptos::prelude::*;

use super::talk::{Purpose, Talk};
use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// The field a comment, an answer or a correction is written in: Ctrl or ⌘
/// and Enter send it.
#[component]
pub(super) fn CommentForm(talk: Talk, purpose: Purpose, text: RwSignal<String>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let opened = purpose != Purpose::Say;

    let id = match &purpose {
        Purpose::Say => "comment-new".to_owned(),
        Purpose::Answer { to, .. } => format!("answer-{to}"),
        Purpose::Correct { id } => format!("correct-{id}"),
    };

    let hint = format!("{id}-hint");
    let label = {
        let purpose = purpose.clone();
        move || match &purpose {
            Purpose::Say => t_string!(i18n, discussion.field).to_owned(),
            Purpose::Answer { name, .. } => {
                t_string!(i18n, discussion.answer_to, name = name).to_string()
            }
            Purpose::Correct { .. } => t_string!(i18n, discussion.correct).to_owned(),
        }
    };
    let corrects = matches!(purpose, Purpose::Correct { .. });
    let is_blank = Memo::new(move |_| text.with(|text| text.trim().is_empty()));
    let purpose = StoredValue::new(purpose);
    let send = move || {
        if !is_blank.get_untracked() {
            talk.send(purpose.get_value(), text, i18n.get_locale_untracked());
        }
    };
    let send_with_keys = move |event: KeyboardEvent| {
        if event.key() == "Enter" && (event.ctrl_key() || event.meta_key()) {
            event.prevent_default();
            send();
        }
    };
    // Each refusal is told by the form it is about.
    let refused = move || {
        let mine = talk.open.with(Option::is_some) == opened;
        talk.refused.get().filter(|_| mine)
    };

    view! {
        <form
            class="comment-form"
            on:submit=move |event| {
                event.prevent_default();
                send();
            }
        >
            <label for=id.clone()>{label}</label>
            <textarea
                id=id
                rows="4"
                maxlength="4000"
                autofocus=opened
                aria-describedby=hint.clone()
                prop:value=move || text.get()
                on:input=move |event| text.set(event_target_value(&event))
                on:keydown=send_with_keys
            />
            <p class="comment-refused" role="alert">{refused}</p>
            <div class="comment-send">
                <small id=hint>{move || t_string!(i18n, discussion.hint)}</small>
                {opened.then(|| view! {
                    <button class="btn btn-line" type="button" on:click=move |_| talk.close()>
                        {move || t_string!(i18n, discussion.cancel)}
                    </button>
                })}
                <button
                    class="btn"
                    type="submit"
                    disabled=move || !hydrated.get() || talk.sending.get() || is_blank.get()
                >
                    {move || {
                        if corrects { t_string!(i18n, discussion.save) } else { t_string!(i18n, discussion.send) }
                    }}
                </button>
            </div>
        </form>
    }
}
