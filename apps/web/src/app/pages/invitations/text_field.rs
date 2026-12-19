use leptos::prelude::*;

/// A labelled text input bound to a signal.
#[component]
pub(super) fn TextField(
    id: &'static str,
    /// The label, in the current language.
    #[prop(into)]
    label: Signal<&'static str>,
    value: RwSignal<String>,
    #[prop(default = "text")] kind: &'static str,
    #[prop(optional)] required: bool,
) -> impl IntoView {
    view! {
        <div class="field">
            <label for=id>{label}</label>
            <input
                id=id
                name=id
                type=kind
                autocomplete="off"
                required=required
                prop:value=move || value.get()
                on:input=move |event| value.set(event_target_value(&event))
            />
        </div>
    }
}
