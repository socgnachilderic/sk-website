use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::select::Options;

/// Two or three options side by side, one of them pressed: a choice seen
/// whole at a glance, where a select would hide it. A radio group: the
/// arrows move the choice, Tab leaves the group.
#[component]
pub(crate) fn Segmented(
    /// The value chosen.
    value: RwSignal<String>,
    options: Options,
    /// What is chosen, for those who do not see the group's place.
    #[prop(into)]
    label: Signal<String>,
) -> impl IntoView {
    let on_key = move |event: KeyboardEvent| {
        let step: isize = match event.key().as_str() {
            "ArrowRight" | "ArrowDown" => 1,
            "ArrowLeft" | "ArrowUp" => -1,
            _ => return,
        };

        event.prevent_default();
        let next = options.with_untracked(|all| {
            let at = value.with_untracked(|chosen| all.iter().position(|(v, _)| v == chosen))?;
            let len = isize::try_from(all.len()).ok()?;
            let at = isize::try_from(at).ok()?;
            let next = usize::try_from((at + step).rem_euclid(len)).ok()?;
            all.get(next).map(|(v, _)| (next, v.clone()))
        });

        if let Some((at, next)) = next {
            value.set(next);

            // The focus follows the choice, as in any radio group.
            if let Some(group) = event
                .current_target()
                .and_then(|target| target.dyn_into::<leptos::web_sys::Element>().ok())
                && let Ok(buttons) = group.query_selector_all("button")
                && let Some(button) = buttons.item(u32::try_from(at).unwrap_or_default())
                && let Ok(button) = button.dyn_into::<leptos::web_sys::HtmlElement>()
            {
                _ = button.focus();
            }
        }
    };

    view! {
        <div class="segmented" role="radiogroup" aria-label=label on:keydown=on_key>
            {move || {
                options
                    .get()
                    .into_iter()
                    .map(|(option, text)| {
                        let pressed = {
                            let option = option.clone();
                            move || value.with(|chosen| *chosen == option)
                        };
                        let checked = pressed.clone();
                        view! {
                            <button
                                type="button"
                                role="radio"
                                aria-checked=move || checked().to_string()
                                tabindex=move || if pressed() { "0" } else { "-1" }
                                on:click=move |_| value.set(option.clone())
                            >
                                {text}
                            </button>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}
