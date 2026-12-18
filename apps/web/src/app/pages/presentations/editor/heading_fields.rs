use leptos::prelude::*;

use super::Draft;
use crate::app::pages::presentations::language_name;
use crate::i18n::{t_string, use_i18n};

/// The title, the recruiter's language and the hook.
#[component]
pub(super) fn HeadingFields() -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::use_draft();

    view! {
        <div class="fields composer-heading">
            <label for="presentation-title">{move || t_string!(i18n, presentations.title_label)}</label>
            <input
                id="presentation-title"
                required
                maxlength="120"
                prop:value=draft.title
                on:input=move |event| draft.title.set(event_target_value(&event))
            />
            <label for="presentation-language">{move || t_string!(i18n, presentations.language_label)}</label>
            <select
                id="presentation-language"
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
            <label for="presentation-hook">{move || t_string!(i18n, presentations.hook_label)}</label>
            <textarea
                id="presentation-hook"
                rows="4"
                aria-describedby="presentation-hook-hint"
                prop:value=draft.hook
                on:input=move |event| draft.hook.set(event_target_value(&event))
            ></textarea>
            <small id="presentation-hook-hint">{move || t_string!(i18n, presentations.hook_hint)}</small>
        </div>
    }
}
