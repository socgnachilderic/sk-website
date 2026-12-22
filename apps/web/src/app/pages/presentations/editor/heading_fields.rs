use leptos::prelude::*;

use super::Draft;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::Segmented;
use crate::shared::hydration::use_hydrated;
use crate::shared::saving::Saving;

/// The title, written straight in the page's heading, and under it the
/// recruiter's language and where saving stands. Both fields belong to
/// the composer form.
#[component]
pub(super) fn TitleFields(saving: RwSignal<Saving>) -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::use_draft();

    view! {
        <label class="sr-only" for="presentation-title">{move || t_string!(i18n, presentations.title_label)}</label>
        <input
            class="title-edit"
            id="presentation-title"
            form="composer"
            required
            maxlength="120"
            spellcheck="false"
            autocomplete="off"
            value=draft.title.get_untracked()
            prop:value=draft.title
            on:input=move |event| draft.title.set(event_target_value(&event))
        />
        <div class="meta">
            <Segmented
                value=draft.language
                options=Locale::choices(i18n)
                label=move || t_string!(i18n, presentations.language_label).to_owned()
            />
            <SaveStatus saving />
        </div>
    }
}

/// Where saving stands: waiting, saved at a time, or failed.
#[component]
fn SaveStatus(saving: RwSignal<Saving>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    view! {
        <span
            class="saved"
            class:busy=move || saving.get() == Saving::Pending
            class:failed=move || matches!(saving.get(), Saving::Failed(_))
            role="status"
        >
            <i aria-hidden="true"></i>
            <span>
                {move || match saving.get() {
                    Saving::Clean | Saving::Changed => {
                        t_string!(i18n, presentations.autosave_idle).to_owned()
                    }
                    Saving::Pending => t_string!(i18n, presentations.saving).to_owned(),
                    Saving::Saved(at) => {
                        td_string!(i18n.get_locale(), presentations.saved_at, time = at.shown(hydrated.get()).time()).to_string()
                    }
                    Saving::Failed(_) => t_string!(i18n, presentations.failed).to_owned(),
                }}
            </span>
        </span>
    }
}

/// The hook: the first lines the recruiter reads, under the owner's name.
#[component]
pub(super) fn HookField() -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::use_draft();

    view! {
        <section class="card">
            <div class="card-body">
                <div class="field">
                    <label for="presentation-hook">{move || t_string!(i18n, presentations.hook_label)}</label>
                    <textarea
                        id="presentation-hook"
                        class="control"
                        rows="3"
                        aria-describedby="presentation-hook-hint"
                        prop:value=draft.hook
                        on:input=move |event| draft.hook.set(event_target_value(&event))
                    ></textarea>
                    <small class="hint" id="presentation-hook-hint">{move || t_string!(i18n, presentations.hook_hint)}</small>
                </div>
            </div>
        </section>
    }
}
