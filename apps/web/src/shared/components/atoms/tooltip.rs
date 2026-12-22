use leptos::prelude::*;

/// A short name shown above what it wraps on hover or keyboard focus,
/// where an icon alone would leave the sighted guessing. The name itself
/// stays on the control (`aria-label`): the bubble only shows it. Escape
/// hides it, until the pointer or the focus leaves.
#[component]
pub(crate) fn Tooltip(#[prop(into)] text: Signal<String>, children: Children) -> impl IntoView {
    let dismissed = RwSignal::new(false);
    view! {
        <span
            class="tip"
            data-dismissed=move || dismissed.get().to_string()
            on:keydown=move |event| {
                if event.key() == "Escape" {
                    dismissed.set(true);
                }
            }
            on:mouseleave=move |_| dismissed.set(false)
            on:focusout=move |_| dismissed.set(false)
        >
            {children()}
            <span class="tip-bubble" aria-hidden="true">{text}</span>
        </span>
    }
}
