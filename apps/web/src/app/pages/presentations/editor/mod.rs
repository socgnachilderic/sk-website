//! The editor of one presentation: its title, language and hook, the
//! subjects chosen in their order with the way each is told, and the
//! catalogue and projects to choose from. Its state is shared by context.

mod choice_panel;
mod draft;
mod heading_fields;
mod invitations;
mod selection_card;
mod selection_tools;
mod telling_field;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_params_map;

use self::choice_panel::ChoicePanel;
use self::draft::Draft;
use self::heading_fields::{HookField, TitleFields};
use self::invitations::InvitationsPanel;
use self::selection_card::SelectionCard;
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Page;
use crate::features::presentations::{EditorView, fetch_presentation_editor, save_presentation};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::PageHead;
use crate::shared::hydration::use_hydrated;

#[component]
pub(crate) fn PresentationEditorPage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let editor = Resource::new(
        move || {
            (
                i18n.get_locale(),
                params.read().get("slug").unwrap_or_default(),
            )
        },
        |(lang, id)| fetch_presentation_editor(lang.code().to_owned(), id),
    );
    let reload = Callback::new(move |()| editor.refetch());
    // The breadcrumb ends on the presentation's title, once read.
    let leaf = RwSignal::new(String::new());

    view! {
        <Workshop
            section=Section::Presentations
            title=|locale, name| td_string!(locale, presentations.title, name = name).to_string()
            leaf=leaf
            wide=true
        >
            <Transition>
                {move || Suspend::new(async move {
                    let view = match editor.await.ok()? {
                        Some(editor) => view! { <Editor editor reload leaf /> }.into_any(),
                        None => {
                            view! {
                                <PageHead title=Signal::derive(move || {
                                    t_string!(i18n, presentations.not_found).to_owned()
                                }) />
                                <a class="more-link" href=move || Page::AdminPresentations.path(i18n.get_locale())>
                                    {move || t_string!(i18n, presentations.back)}
                                </a>
                            }
                                .into_any()
                        }
                    };
                    Some(view)
                })}
            </Transition>
        </Workshop>
    }
}

/// The editor around a presentation read from the server.
#[component]
fn Editor(
    editor: EditorView,
    /// Reads the presentation again, after its language changed: the
    /// choices are named in it.
    reload: Callback<()>,
    /// The end of the breadcrumb.
    leaf: RwSignal<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::new(editor);
    provide_context(draft);
    Effect::new(move |_| leaf.set(draft.title.get()));
    let hydrated = use_hydrated();
    let pending = RwSignal::new(false);
    let outcome = RwSignal::new(None::<bool>);

    let save = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        pending.set(true);
        outcome.set(None);
        let saved_language = draft.saved_language.get_value();
        spawn_local(async move {
            let language = draft.language.get_untracked();
            let hook = draft.hook.get_untracked();
            let result = save_presentation(
                draft.id.get_value(),
                language.clone(),
                draft.title.get_untracked(),
                (!hook.trim().is_empty()).then_some(hook),
                draft.selections.get_untracked(),
            )
            .await;
            pending.set(false);
            outcome.set(Some(result.is_ok()));
            if result.is_ok() && language != saved_language {
                reload.run(());
            }
        });
    };

    view! {
        <header class="page-head composer-head">
            <div>
                <TitleFields />
            </div>
            <div class="actions">
                <p class="done" role="status">
                    {move || (outcome.get() == Some(true)).then(|| t_string!(i18n, presentations.saved))}
                </p>
                <p class="failure" role="alert">
                    {move || (outcome.get() == Some(false)).then(|| t_string!(i18n, presentations.failed))}
                </p>
                <button class="btn" type="submit" form="composer" disabled=move || pending.get() || !hydrated.get()>
                    {move || t_string!(i18n, presentations.save)}
                </button>
            </div>
        </header>
        <div class="workbench">
            <ChoicePanel />
            <div class="compose">
                <form class="compose-form" id="composer" on:submit=save>
                    <HookField />
                    <section class="card" aria-labelledby="chosen-heading">
                        <header class="card-head">
                            <h2 id="chosen-heading">{move || t_string!(i18n, presentations.chosen_heading)}</h2>
                            <span class="card-note">{move || draft.selections.with(Vec::len)}</span>
                        </header>
                        <div class="card-body">
                            <ol class="selections">
                                <For
                                    each=move || draft.selections.get()
                                    key=Draft::key
                                    let(selection)
                                >
                                    <SelectionCard selection />
                                </For>
                            </ol>
                            <p class="hint" class:hidden=move || !draft.selections.with(Vec::is_empty)>
                                {move || t_string!(i18n, presentations.chosen_empty)}
                            </p>
                        </div>
                    </section>
                </form>
                <InvitationsPanel presentation=draft.id.get_value() />
            </div>
        </div>
    }
}
