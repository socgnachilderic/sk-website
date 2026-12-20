use leptos::prelude::*;

/// A drawn checkbox: native underneath, so the keyboard, forms and
/// assistive technologies keep working. `mixed` shows a dash, for a box
/// that stands for several of which only some are ticked.
///
/// It reads plain closures rather than signals of its own: a row kept on
/// screen while its list reloads may still be asked, after the signals
/// made for it are gone, so they should read the list's state only.
#[component]
pub(crate) fn Checkbox(
    checked: impl Fn() -> bool + Send + Sync + 'static,
    mixed: impl Fn() -> bool + Send + Sync + 'static,
    /// What it ticks, for assistive technologies.
    label: impl Fn() -> String + Send + Sync + 'static,
    /// Called with the new state when it is clicked.
    changed: impl Fn(bool) + 'static,
) -> impl IntoView {
    view! {
        <input
            class="checkbox"
            type="checkbox"
            aria-label=label
            prop:checked=checked
            prop:indeterminate=mixed
            on:change=move |event| changed(event_target_checked(&event))
        />
    }
}
