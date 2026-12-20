use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use super::languages;
use crate::app::routes::Detail;
use crate::features::presentations::create_presentation;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Alert, Segmented};
use crate::shared::hydration::use_hydrated;

/// Starts a presentation from a title and the recruiter's language, then
/// opens it in the editor. Shown in a dialog, from the page's action.
#[component]
pub(super) fn NewPresentationForm(
    /// Closes the dialog.
    close: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let title = RwSignal::new(String::new());
    let language = RwSignal::new(i18n.get_locale_untracked().code().to_owned());
    let pending = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let hydrated = use_hydrated();
    let navigate = use_navigate();
    let languages = languages(i18n);

    let create = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        pending.set(true);
        failed.set(false);
        let navigate = navigate.clone();
        spawn_local(async move {
            if let Ok(id) =
                create_presentation(title.get_untracked(), language.get_untracked()).await
            {
                let path = Detail::AdminPresentation.path(i18n.get_locale_untracked(), &id);
                navigate(&path, leptos_router::NavigateOptions::default());
            } else {
                pending.set(false);
                failed.set(true);
            }
        });
    };

    view! {
        <form class="modal-form" on:submit=create>
            <div class="field">
                <label for="presentation-title">{move || t_string!(i18n, presentations.title_label)}</label>
                <input
                    id="presentation-title"
                    autofocus
                    required
                    maxlength="120"
                    placeholder=move || t_string!(i18n, presentations.title_placeholder)
                    prop:value=title
                    on:input=move |event| title.set(event_target_value(&event))
                />
            </div>
            <div class="field">
                <span class="field-label">{move || t_string!(i18n, presentations.language_label)}</span>
                <Segmented
                    value=language
                    options=languages
                    label=move || t_string!(i18n, presentations.language_label).to_owned()
                />
            </div>
            <Alert message=Signal::derive(move || failed.get().then(|| t_string!(i18n, presentations.failed).to_owned())) />
            <footer class="modal-foot">
                <button class="btn btn-line" type="button" on:click=move |_| close.run(())>
                    {move || t_string!(i18n, presentations.cancel)}
                </button>
                <button
                    class="btn"
                    type="submit"
                    disabled=move || pending.get() || !hydrated.get() || title.get().trim().is_empty()
                >
                    {move || t_string!(i18n, presentations.create)}
                </button>
            </footer>
        </form>
    }
}
