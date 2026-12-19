use leptos::prelude::*;

use super::Draft;
use super::autosave::Saving;
use crate::app::pages::presentations::language_name;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;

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
            <label class="lang-pick">
                <span class="sr-only">{move || t_string!(i18n, presentations.language_label)}</span>
                <select
                    id="presentation-language"
                    form="composer"
                    prop:value=draft.language
                    on:change=move |event| draft.language.set(event_target_value(&event))
                >
                    {["fr", "en"]
                        .into_iter()
                        .map(|code| {
                            view! {
                                <option value=code selected=move || draft.language.get() == code>
                                    {move || language_name(i18n.get_locale(), code)}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            </label>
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
            class:failed=move || saving.get() == Saving::Failed
            role="status"
        >
            <i aria-hidden="true"></i>
            <span>
                {move || match saving.get() {
                    Saving::Idle => t_string!(i18n, presentations.autosave_idle).to_owned(),
                    Saving::Pending => t_string!(i18n, presentations.saving).to_owned(),
                    Saving::Saved(at) => {
                        td_string!(i18n.get_locale(), presentations.saved_at, time = at.shown(hydrated.get()).time()).to_string()
                    }
                    Saving::Failed => t_string!(i18n, presentations.failed).to_owned(),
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
