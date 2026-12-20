use leptos::prelude::*;

/// The shape of a list while it loads: a few ruled lines. It shows only
/// once the wait is felt (after 150 ms, in CSS), so a quick answer never
/// flashes it, and it stands still for those who ask for less motion.
#[component]
pub(crate) fn Skeleton(
    /// How many lines it draws.
    #[prop(default = 4)]
    lines: usize,
    /// Read out while it shows.
    #[prop(into)]
    label: Signal<String>,
) -> impl IntoView {
    view! {
        <div class="skeleton" role="status">
            <span class="sr-only">{label}</span>
            {(0..lines).map(|_| view! { <span class="skeleton-line" aria-hidden="true"></span> }).collect_view()}
        </div>
    }
}
