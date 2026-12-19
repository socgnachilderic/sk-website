use leptos::prelude::*;
use leptos_icons::Icon;

use super::Draft;
use crate::app::pages::presentation::SentPaper;
use crate::features::presentations::preview_presentation;
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};

/// What the recruiter will read, told by the server as it would send it,
/// drawn again after each save. On a narrow screen it takes the place of
/// the composition while `previewing`.
#[component]
pub(super) fn PreviewPane(
    /// Successful saves: each one draws the preview again.
    saves: RwSignal<u32>,
    previewing: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::use_draft();
    let name = use_context::<OwnerIdentity>()
        .map(|owner| owner.full_name())
        .unwrap_or_default();
    let name = StoredValue::new(name);
    // Composed in the browser only, after each save: the server's page and
    // the hydrated one agree on an empty sheet.
    let preview = LocalResource::new(move || {
        saves.track();
        let hook = draft.hook.get_untracked();
        preview_presentation(
            draft.language.get_untracked(),
            draft.title.get_untracked(),
            (!hook.trim().is_empty()).then_some(hook),
            draft.selections.get_untracked(),
        )
    });

    view! {
        <aside class="preview" aria-labelledby="preview-heading">
            <div class="preview-head">
                <h2 class="caps" id="preview-heading">{move || t_string!(i18n, presentations.preview_heading)}</h2>
                <button
                    class="ghost preview-switch"
                    type="button"
                    aria-label=move || t_string!(i18n, presentations.preview_back)
                    on:click=move |_| previewing.set(false)
                >
                    <Icon icon=icondata_lu::LuX />
                </button>
            </div>
            <div class="sheet-paper">
                <Transition>
                    {move || Suspend::new(async move {
                        let view = match preview.await {
                            Ok(presentation) => {
                                view! { <SentPaper presentation name=name.get_value() /> }.into_any()
                            }
                            Err(_) => view! {
                                <p class="hint">{move || t_string!(i18n, presentations.preview_failed)}</p>
                            }
                                .into_any(),
                        };
                        view
                    })}
                </Transition>
            </div>
        </aside>
    }
}
