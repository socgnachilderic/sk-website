use leptos::prelude::*;

/// Where the sheet is torn from the tracing paper, along a pencil line.
#[component]
pub(super) fn TornEdge() -> impl IntoView {
    view! {
        <svg class="torn-edge" viewBox="0 0 28 400" preserveAspectRatio="none" aria-hidden="true">
            <path class="paper" d="M0 0H12C22 34 4 70 13 110S24 182 11 226 3 300 15 342 10 386 12 400H0Z" />
            <path class="pencil" d="M12 0C22 34 4 70 13 110S24 182 11 226 3 300 15 342 10 386 12 400" />
        </svg>
    }
}
