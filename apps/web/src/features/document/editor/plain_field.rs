use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use crate::shared::hydration::use_hydrated;

/// A field of plain text written in place: the title or the summary.
#[component]
pub(crate) fn PlainField(
    value: RwSignal<String>,
    /// The element's class, as the published page draws it.
    class: &'static str,
    placeholder: Signal<&'static str>,
    /// The heading level, for the title; a paragraph otherwise.
    #[prop(optional)]
    heading: bool,
    /// What Enter does instead of a new line.
    enter: Callback<()>,
) -> impl IntoView {
    // An empty text would still be a node, and hide the placeholder.
    let initial = Some(value.get_untracked()).filter(|text| !text.is_empty());
    // Typed before the browser takes the page over, a text would no longer
    // be the one the server drew.
    let hydrated = use_hydrated();
    let editable = move || hydrated.get().then_some("plaintext-only");
    let input = move |event: leptos::ev::Event| {
        if let Some(element) = event
            .current_target()
            .and_then(|target| target.dyn_into::<leptos::web_sys::Element>().ok())
        {
            value.set(element.text_content().unwrap_or_default());
        }
    };
    let keydown = move |event: leptos::ev::KeyboardEvent| {
        if event.key() == "Enter" {
            event.prevent_default();
            enter.run(());
        }
    };

    if heading {
        view! {
            <h1 class=class contenteditable=editable data-placeholder=placeholder on:input=input on:keydown=keydown>
                {initial}
            </h1>
        }
        .into_any()
    } else {
        view! {
            <p class=class contenteditable=editable data-placeholder=placeholder on:input=input on:keydown=keydown>
                {initial}
            </p>
        }
        .into_any()
    }
}
