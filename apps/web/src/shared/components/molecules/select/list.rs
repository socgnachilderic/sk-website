use leptos::ev::KeyboardEvent;
use leptos::html::Ul;
use leptos::prelude::*;

use super::Options;

/// The identifier of the option at `at` in the select named `field`.
pub(super) fn option_id(field: &str, at: usize) -> String {
    format!("{field}-option-{at}")
}

/// The open list of a select: it takes the focus, keeps the highlighted
/// option in sight and names it to assistive technologies.
#[component]
pub(super) fn OptionList(
    field: StoredValue<String>,
    open: RwSignal<bool>,
    active: RwSignal<usize>,
    value: RwSignal<String>,
    options: Options,
    choose: Callback<usize>,
    on_key: Callback<KeyboardEvent>,
) -> impl IntoView {
    let list = NodeRef::<Ul>::new();
    let id_of = move |at: usize| field.with_value(|field| option_id(field, at));
    // On the next frame: the list must be drawn open before it can take
    // the focus.
    Effect::new(move |_| {
        let at = active.get();

        if open.get() {
            request_animation_frame(move || {
                if let Some(list) = list.get_untracked() {
                    _ = list.focus();

                    if let Ok(Some(option)) = list.query_selector(&format!("#{}", id_of(at))) {
                        option.scroll_into_view_with_bool(false);
                    }
                }
            });
        }
    });

    view! {
        <ul
            class="select-list"
            id=field.with_value(|field| format!("{field}-list"))
            role="listbox"
            tabindex="-1"
            aria-labelledby=field.with_value(|field| format!("{field}-label"))
            aria-activedescendant=move || open.get().then(|| id_of(active.get()))
            node_ref=list
            on:keydown=move |event| on_key.run(event)
        >
            {move || {
                options
                    .get()
                    .into_iter()
                    .enumerate()
                    .map(|(at, (option, label))| {
                        let selected = move || value.with(|chosen| *chosen == option);
                        view! {
                            <li
                                id=id_of(at)
                                role="option"
                                aria-selected=move || selected().to_string()
                                data-active=move || (active.get() == at).to_string()
                                on:mousemove=move |_| active.set(at)
                                on:click=move |_| choose.run(at)
                            >
                                {label}
                            </li>
                        }
                    })
                    .collect_view()
            }}
        </ul>
    }
}
