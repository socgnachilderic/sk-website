use leptos::ev;
use leptos::html::{Button, Div};
use leptos::prelude::*;
use leptos_use::on_click_outside;

/// What every menu does to close: a click anywhere else, or Escape, which
/// gives the focus back to the button that opened it.
pub(crate) fn use_dismiss(open: RwSignal<bool>, container: NodeRef<Div>, button: NodeRef<Button>) {
    let _ = on_click_outside(container, move |_| open.set(false));
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" && open.get_untracked() {
            open.set(false);
            if let Some(button) = button.get_untracked() {
                _ = button.focus();
            }
        }
    });
    on_cleanup(move || escape.remove());
}
