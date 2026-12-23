//! The editor of one presentation: its title, language and hook, the
//! subjects chosen in their order with the way each is told, the catalogue
//! and projects to choose from, and beside them what the recruiter will
//! read. It saves by itself; its state is shared by context.

mod autosave;
mod choice_panel;
mod draft;
mod heading_fields;
mod preview_pane;
mod selection_card;
mod selection_tools;
mod telling_field;

use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::hooks::use_params_map;

use self::autosave::autosave;
use self::choice_panel::ChoicePanel;
use self::draft::Draft;
use self::heading_fields::{HookField, TitleFields};
use self::preview_pane::PreviewPane;
use self::selection_card::SelectionCard;
use crate::app::layout::{Section, Workshop};
use crate::app::pages::invitations::InviteDrawer;
use crate::app::routes::{Detail, Page};
use crate::features::invitations::fetch_invitations;
use crate::features::presentations::{EditorView, fetch_presentation_editor};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{PageHead, Tab, Tabs};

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
        |(lang, id)| fetch_presentation_editor(lang, id),
    );
    let reload = Callback::new(move |()| editor.refetch());
    // The breadcrumb ends on the presentation's title, once read.
    let leaf = RwSignal::new(String::new());

    view! {
        <Workshop
            section=Section::Applications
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
    let (saving, saves) = autosave(draft, reload);
    let inviting = RwSignal::new(false);
    let previewing = RwSignal::new(false);
    let id = draft.id.get_value();
    // Counted in the browser only, and told by an effect: read in the page, it
    // could make the server give the page up.
    let invitations = LocalResource::new(move || {
        fetch_invitations(i18n.get_locale(), Some(draft.id.get_value()))
    });
    let count = RwSignal::new(None::<usize>);
    Effect::new(move |_| {
        if let Some(found) = invitations.get() {
            count.set(found.ok().map(|found| found.len()));
        }
    });
    let invited = Callback::new(move |()| invitations.refetch());
    let to_invitations = move || {
        format!(
            "{}?presentation={}",
            Page::AdminInvitations.path(i18n.get_locale()),
            draft.id.get_value()
        )
    };

    view! {
        <header class="page-head composer-head">
            <div>
                <TitleFields saving />
            </div>
            <div class="actions">
                <button class="btn" type="button" aria-controls="invite" on:click=move |_| inviting.set(true)>
                    <Icon icon=icondata_lu::LuSend />
                    {move || t_string!(i18n, invitations.invite_heading)}
                </button>
            </div>
        </header>
        <Tabs
            label=move || t_string!(i18n, presentations.tabs).to_owned()
            tabs=vec![
                Tab {
                    href: Signal::derive(move || Detail::AdminPresentation.path(i18n.get_locale(), &id)),
                    label: Signal::derive(move || t_string!(i18n, presentations.composition).to_owned()),
                    count: Signal::stored(None),
                    current: true,
                },
                Tab {
                    href: Signal::derive(to_invitations),
                    label: Signal::derive(move || t_string!(i18n, invitations.heading).to_owned()),
                    count: count.into(),
                    current: false,
                },
            ]
        />
        <div class="workbench" class:previewing=move || previewing.get()>
            <ChoicePanel />
            <div class="compose">
                <form class="compose-form" id="composer" on:submit=|event| event.prevent_default()>
                    <HookField />
                    <section class="card" aria-labelledby="chosen-heading">
                        <header class="card-head">
                            <h2 id="chosen-heading">{move || t_string!(i18n, presentations.chosen_heading)}</h2>
                            <span class="card-note">{move || draft.selections.with(Vec::len)}</span>
                            <button class="btn btn-sm btn-line preview-switch" type="button" on:click=move |_| previewing.set(true)>
                                <Icon icon=icondata_lu::LuEye />
                                {move || t_string!(i18n, presentations.preview)}
                            </button>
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
                        <footer class="compose-foot">
                            <span>{move || t_string!(i18n, presentations.autosave_note)}</span>
                        </footer>
                    </section>
                </form>
            </div>
            <PreviewPane saves previewing />
        </div>
        <InviteDrawer
            open=inviting
            presentations=Signal::derive(move || vec![(draft.id.get_value(), draft.title.get())])
            chosen=Signal::derive(move || Some(draft.id.get_value()))
            reload=invited
        />
    }
}
