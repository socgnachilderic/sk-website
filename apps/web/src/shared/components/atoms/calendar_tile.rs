use leptos::prelude::*;

/// A tear-off calendar page: two rings, a vermilion header, the day of the
/// month (`··` when there is none yet).
#[component]
pub(crate) fn CalendarTile(
    day: Signal<Option<u32>>,
    /// Drawn larger, as the heading of a calendar sheet.
    #[prop(optional)]
    large: bool,
) -> impl IntoView {
    view! {
        <svg class="calendar-tile" class:large=large viewBox="0 0 40 40" aria-hidden="true">
            <rect class="calendar-page" x="4" y="7" width="32" height="30" rx="5" />
            <path class="calendar-head" d="M4 12a5 5 0 0 1 5-5h22a5 5 0 0 1 5 5v3H4z" />
            <line class="calendar-ring" x1="13" y1="4" x2="13" y2="10" />
            <line class="calendar-ring" x1="27" y1="4" x2="27" y2="10" />
            <text x="20" y="31">
                {move || day.get().map_or_else(|| "··".to_owned(), |day| format!("{day:02}"))}
            </text>
        </svg>
    }
}
