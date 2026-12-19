use leptos::prelude::*;

use super::Draft;
use crate::app::pages::presentations::language_name;
use crate::i18n::{t_string, use_i18n};

/// The title, written straight in the page's heading, and the recruiter's
/// language under it. Both belong to the composer form.
#[component]
pub(super) fn TitleFields() -> impl IntoView {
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
        </div>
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
