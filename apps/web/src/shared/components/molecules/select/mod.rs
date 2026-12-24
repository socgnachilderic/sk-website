//! A select drawn like the site's menus rather than the browser's: a field
//! showing the choice, opening a list where the current one wears the
//! marble. It behaves as a listbox: arrows, Home and End move, a letter
//! jumps to the next option it starts, Enter or Space chooses, Escape and
//! a click elsewhere close.

mod keys;
mod list;

use leptos::ev::KeyboardEvent;
use leptos::html::{Button, Div};
use leptos::prelude::*;

use self::list::OptionList;
use super::dismiss::use_dismiss;
use crate::shared::components::ChevronIcon;

/// A list of options picked from: `(value, label)` in order.
pub(crate) type Options = Signal<Vec<(String, String)>>;

#[component]
pub(crate) fn Select(
    /// Names the field: a `<label>` names it with `{id}-label`.
    #[prop(into)]
    id: String,
    /// The value chosen.
    value: RwSignal<String>,
    options: Options,
    /// Called with the value once it is chosen.
    #[prop(optional)]
    on_change: Option<Callback<String>>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let active = RwSignal::new(0_usize);
    let container = NodeRef::<Div>::new();
    let button = NodeRef::<Button>::new();
    use_dismiss(open, container, button);

    let labelled_by = format!("{id}-label {id}");
    let list_id = format!("{id}-list");
    let field = StoredValue::new(id.clone());
    let current = move || {
        options.with(|all| value.with(|chosen| all.iter().position(|(option, _)| option == chosen)))
    };
    let shown = move || {
        options.with(|all| {
            current()
                .and_then(|at| all.get(at))
                .map(|(_, label)| label.clone())
                .unwrap_or_default()
        })
    };
    let show = move || {
        active.set(current().unwrap_or(0));
        open.set(true);
    };
    let choose = Callback::new(move |at: usize| {
        let picked = options.with_untracked(|all| all.get(at).map(|(value, _)| value.clone()));

        if let Some(picked) = picked {
            value.set(picked.clone());

            if let Some(on_change) = on_change {
                on_change.run(picked);
            }
        }

        open.set(false);

        if let Some(button) = button.get_untracked() {
            _ = button.focus();
        }
    });
    let on_key = Callback::new(move |event: KeyboardEvent| {
        let key = event.key();
        let len = options.with_untracked(Vec::len);

        if let Some(at) = keys::moved(&key, active.get_untracked(), len) {
            event.prevent_default();
            active.set(at);
        } else if key == "Enter" || key == " " {
            event.prevent_default();
            choose.run(active.get_untracked());
        } else if key == "Tab" {
            open.set(false);
        } else if key.chars().count() == 1 {
            let labels: Vec<String> =
                options.with_untracked(|all| all.iter().map(|(_, label)| label.clone()).collect());

            if let Some(at) = keys::typed_ahead(&labels, active.get_untracked(), &key) {
                active.set(at);
            }
        }
    });

    view! {
        <div class="select" data-open=move || open.get().to_string() node_ref=container>
            <button
                id=id
                class="select-btn"
                type="button"
                aria-haspopup="listbox"
                aria-expanded=move || open.get().to_string()
                aria-controls=list_id
                aria-labelledby=labelled_by
                node_ref=button
                on:click=move |_| if open.get_untracked() { open.set(false) } else { show() }
                on:keydown=move |event| {
                    if matches!(event.key().as_str(), "ArrowDown" | "ArrowUp" | "Enter" | " ") {
                        event.prevent_default();
                        show();
                    }
                }
            >
                <span>{shown}</span>
                <ChevronIcon />
            </button>
            <OptionList field open active value options choose on_key />
        </div>
    }
}
