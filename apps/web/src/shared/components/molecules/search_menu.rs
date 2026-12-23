//! A button that shows what is picked and opens a menu to pick another: a
//! search field over the list of every choice. Picking closes it, as do
//! Escape and a click beside it; the focus goes back to the button.

use icondata_lu::{LuChevronDown, LuSearch};
use leptos::html::Button;
use leptos::prelude::*;
use leptos_icons::Icon;

use super::combobox::{Choice, Combobox};
use crate::shared::browser;

/// About how tall the menu is, to tell whether it fits under its button.
const MENU_HEIGHT: f64 = 380.0;

#[component]
pub(crate) fn SearchMenu(
    id: &'static str,
    /// The id of the search field inside the menu.
    search_id: &'static str,
    /// What is typed in the menu's search field.
    query: RwSignal<String>,
    choices: Signal<Vec<Choice>>,
    #[prop(into)] searching: Signal<bool>,
    picked: RwSignal<Option<Choice>>,
    /// Names the button.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)] placeholder: Signal<String>,
    #[prop(into)] nothing: Signal<String>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let above = RwSignal::new(false);
    let button = NodeRef::<Button>::new();

    let close = Callback::new(move |()| {
        // The button takes the focus before the menu goes, so that its field
        // leaving takes nothing with it.
        if let Some(button) = button.get_untracked() {
            let _ = button.focus();
        }

        open.set(false);
        query.set(String::new());
    });
    let show = move |_| {
        above.set(
            button
                .get_untracked()
                .is_some_and(|button| browser::opens_above(&button, MENU_HEIGHT)),
        );
        open.set(true);
    };
    // A pick closes the menu.
    Effect::new(move |previous: Option<Option<String>>| {
        let key = picked.with(|picked| picked.as_ref().map(|choice| choice.key.clone()));

        if previous.is_some_and(|previous| previous != key) && open.get_untracked() {
            close.run(());
        }

        key
    });

    view! {
        <div class="search-menu" class:open=move || open.get() class:above=move || above.get()>
            <button
                id=id
                type="button"
                class="search-menu-button"
                aria-haspopup="dialog"
                aria-expanded=move || open.get().to_string()
                aria-label=move || {
                    let shown = picked.with(|picked| picked.as_ref().map(|choice| choice.label.clone()));
                    shown.map_or_else(|| label.get(), |shown| format!("{}, {shown}", label.get()))
                }
                node_ref=button
                on:click=show
            >
                <span class="combobox-lead" aria-hidden="true">
                    {move || picked.with(|picked| picked.as_ref().and_then(|choice| choice.lead.clone()))}
                </span>
                <span class="search-menu-label">
                    {move || picked.with(|picked| picked.as_ref().map(|choice| choice.label.clone()))}
                </span>
                <span class="search-menu-chevron" aria-hidden="true">
                    <Icon icon=LuChevronDown />
                </span>
            </button>
            <Show when=move || open.get()>
                <div class="search-menu-backdrop" on:click=move |_| close.run(())></div>
                <div class="search-menu-panel" role="dialog" aria-label=move || label.get()>
                    <Combobox
                        id=search_id
                        query
                        choices
                        searching
                        picked
                        placeholder
                        nothing
                        icon=LuSearch
                        inline=true
                        autofocus=true
                        on_escape=close
                        label
                    />
                </div>
            </Show>
        </div>
    }
}
