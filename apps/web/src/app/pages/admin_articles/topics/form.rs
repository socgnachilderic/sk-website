use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::features::blog::{OwnerTopicView, name_topic};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Toaster};
use crate::shared::hydration::use_hydrated;

/// Names a topic in both languages: a new one, or `topic` renamed.
#[component]
pub(super) fn TopicForm(
    topic: Option<OwnerTopicView>,
    /// Closes the dialog.
    close: Callback<()>,
    /// Called once the topics have changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let slug = topic.as_ref().map(|topic| topic.slug.clone());
    let renaming = slug.is_some();
    let french = RwSignal::new(topic.as_ref().map(|t| t.french.clone()).unwrap_or_default());
    let english = RwSignal::new(
        topic
            .as_ref()
            .map(|t| t.english.clone())
            .unwrap_or_default(),
    );
    let pending = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let slug = StoredValue::new(slug);

    let save = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        pending.set(true);
        failed.set(false);
        spawn_local(async move {
            let saved = name_topic(
                slug.get_value(),
                french.get_untracked().trim().to_owned(),
                english.get_untracked().trim().to_owned(),
            )
            .await;
            pending.set(false);

            if saved.is_ok() {
                toaster.say(td_string!(i18n.get_locale_untracked(), filing.topic_saved).to_owned());
                changed.run(());
                close.run(());
            } else {
                failed.set(true);
            }
        });
    };
    let blank = move || french.get().trim().is_empty() || english.get().trim().is_empty();

    view! {
        <form class="modal-form" on:submit=save>
            <div class="field">
                <label for="topic-french">{move || t_string!(i18n, filing.french_name)}</label>
                <input
                    id="topic-french"
                    autofocus
                    required
                    maxlength="40"
                    lang="fr"
                    prop:value=french
                    on:input=move |event| french.set(event_target_value(&event))
                />
            </div>
            <div class="field">
                <label for="topic-english">{move || t_string!(i18n, filing.english_name)}</label>
                <input
                    id="topic-english"
                    required
                    maxlength="40"
                    lang="en"
                    prop:value=english
                    on:input=move |event| english.set(event_target_value(&event))
                />
                <p class="hint">
                    {move || {
                        if renaming {
                            t_string!(i18n, filing.slug_kept)
                        } else {
                            t_string!(i18n, filing.slug_note)
                        }
                    }}
                </p>
            </div>
            <Alert message=Signal::derive(move || failed.get().then(|| t_string!(i18n, filing.topic_failed).to_owned())) />
            <footer class="modal-foot">
                <button class="btn btn-line" type="button" on:click=move |_| close.run(())>
                    {move || t_string!(i18n, writing.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get() || blank()>
                    {move || t_string!(i18n, filing.save)}
                </button>
            </footer>
        </form>
    }
}
