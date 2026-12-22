//! A text field that suggests what to pick, as the ARIA combobox pattern
//! describes it: type to filter, arrows to move, Enter to pick, Escape to
//! close. What it suggests comes from its parent, which searches as it likes
//! (a debounced server function for places). The list unrolls under the
//! field, or over it when the page has no room left below; inline, it stays
//! open under the field, as in a menu.

mod choice;
mod list;
mod machine;
mod typing;

use leptos::html::{Input, Ul};
use leptos::prelude::*;
use leptos_icons::Icon;

pub(crate) use choice::Choice;
use list::{ChoiceList, option_id};
use machine::Machine;
pub(crate) use typing::{TYPING_PAUSE_MS, kept_results, search_text};

#[component]
pub(crate) fn Combobox(
    id: &'static str,
    /// What is typed: the parent searches from it.
    query: RwSignal<String>,
    /// What the search found for it.
    choices: Signal<Vec<Choice>>,
    /// Whether a search is under way.
    #[prop(into)]
    searching: Signal<bool>,
    /// What was picked; typing again forgets it, unless inline.
    picked: RwSignal<Option<Choice>>,
    #[prop(into)] placeholder: Signal<String>,
    /// Said in the list when the search found nothing.
    #[prop(into)]
    nothing: Signal<String>,
    /// The line icon in the field while nothing picked shows its own lead.
    #[prop(optional)]
    icon: Option<icondata_core::Icon>,
    /// The list stays open under the field, and picking clears the field.
    #[prop(optional)]
    inline: bool,
    /// Takes the focus once drawn, as in a menu just opened.
    #[prop(optional)]
    autofocus: bool,
    /// Called on Escape, inline.
    #[prop(optional)]
    on_escape: Option<Callback<()>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    /// The id of the message that describes the field, when it is wrong.
    #[prop(optional)]
    described_by: Option<&'static str>,
    /// Names the field when no `<label>` does.
    #[prop(into, optional)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let machine = Machine {
        id,
        inline,
        query,
        choices,
        picked,
        open: RwSignal::new(inline),
        above: RwSignal::new(false),
        active: RwSignal::new(None),
        field: NodeRef::<Input>::new(),
        list: NodeRef::<Ul>::new(),
        on_escape,
    };
    let Machine {
        open,
        above,
        active,
        field,
        list,
        ..
    } = machine;
    let expanded = Signal::derive(move || open.get() && !disabled.get());
    let pick = Callback::new(move |choice: Choice| machine.pick(choice));
    Effect::new(move |_| {
        if autofocus && let Some(field) = field.get() {
            let _ = field.focus();
        }
    });
    let lead = move || picked.with(|picked| picked.as_ref().and_then(|choice| choice.lead.clone()));
    let shows_lead = move || !inline && lead().is_some();

    view! {
        <div
            class="combobox"
            class:open=expanded
            class:above=move || above.get()
            class:inline=inline
            class:with-icon=icon.is_some()
        >
            <span class="combobox-icon" aria-hidden="true">
                <Show when=shows_lead fallback=move || icon.map(|icon| view! { <Icon icon /> })>
                    <span class="combobox-lead">{lead}</span>
                </Show>
            </span>
            <input
                id=id
                name=id
                type="text"
                role="combobox"
                autocomplete="off"
                spellcheck="false"
                aria-autocomplete="list"
                aria-controls=format!("{id}-choices")
                aria-expanded=move || expanded.get().to_string()
                aria-activedescendant=move || active.get().map(|key| option_id(id, &key))
                aria-invalid=move || invalid.get().then_some("true")
                aria-describedby=described_by
                aria-label=move || label.get()
                placeholder=placeholder
                disabled=disabled
                node_ref=field
                prop:value=move || query.get()
                on:input=move |event| machine.typed(event_target_value(&event))
                on:focus=move |_| machine.unroll()
                on:blur=move |_| {
                    if !inline {
                        open.set(false);
                    }
                }
                on:keydown=move |event| machine.keydown(&event)
            />
            <ChoiceList id choices searching picked active nothing expanded list pick />
        </div>
    }
}
