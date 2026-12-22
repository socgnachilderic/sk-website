use leptos::prelude::*;
use leptos_icons::Icon;

/// A field that narrows a list as one types. The page's `/` shortcut
/// reaches it through `data-filter`.
#[component]
pub(crate) fn SearchField(
    /// What is typed.
    value: RwSignal<String>,
    /// What the field searches, as its placeholder and its accessible name.
    #[prop(into)]
    label: Signal<String>,
) -> impl IntoView {
    view! {
        <label class="field-search">
            <span aria-hidden="true">
                <Icon icon=icondata_lu::LuSearch />
            </span>
            <input
                type="search"
                data-filter=""
                autocomplete="off"
                spellcheck="false"
                placeholder=label
                aria-label=label
                prop:value=move || value.get()
                on:input=move |event| value.set(event_target_value(&event))
            />
        </label>
    }
}
