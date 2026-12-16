//! The days of the sheet, six weeks from Monday, moved through with the
//! keyboard.

use leptos::html::Div;
use leptos::prelude::*;

use super::calendar::{sheet, shifted, today};
use crate::i18n::use_i18n;
use crate::shared::i18n::{Date, weekday_name};

/// Puts the focus on the day in hand, once it is drawn.
pub(super) fn focus_day(grid: NodeRef<Div>, draft: RwSignal<Date>) {
    #[cfg(feature = "hydrate")]
    request_animation_frame(move || {
        use wasm_bindgen::JsCast;
        let selector = format!("[data-day=\"{}\"]", draft.get_untracked().iso());
        if let Some(day) = grid
            .get_untracked()
            .and_then(|grid| grid.query_selector(&selector).ok().flatten())
            .and_then(|day| day.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = day.focus();
        }
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = (grid, draft);
}

/// The day reached from `day` by a key, if the key moves.
fn moved(day: Date, key: &str) -> Option<Date> {
    let by_days = |days: i64| Date::from_epoch_days(day.epoch_days() + days);
    match key {
        "ArrowLeft" => Some(by_days(-1)),
        "ArrowRight" => Some(by_days(1)),
        "ArrowUp" => Some(by_days(-7)),
        "ArrowDown" => Some(by_days(7)),
        "PageUp" => Some(shifted(day, -1)),
        "PageDown" => Some(shifted(day, 1)),
        _ => None,
    }
}

#[component]
pub(super) fn DayGrid(
    draft: RwSignal<Date>,
    value: RwSignal<Option<Date>>,
    latest: Signal<Option<Date>>,
    grid: NodeRef<Div>,
    /// Picks the day in hand.
    confirm: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let allowed = move |day: Date| {
        latest
            .get()
            .is_none_or(|latest| day.epoch_days() <= latest.epoch_days())
    };
    let keydown = move |event: leptos::ev::KeyboardEvent| {
        if event.key() == "Enter" {
            event.prevent_default();
            confirm.run(());
        } else if let Some(day) = moved(draft.get_untracked(), &event.key()) {
            event.prevent_default();
            draft.set(day);
            focus_day(grid, draft);
        }
    };
    let day_cell = move |day: Date, shown: Date, today: Option<Date>| {
        let in_hand = day == shown;
        view! {
            <button
                type="button"
                role="gridcell"
                data-day=day.iso()
                tabindex=if in_hand { "0" } else { "-1" }
                class="date-day"
                class:outside=day.month != shown.month
                class:sunday=day.weekday() == 6
                class:today=today == Some(day)
                class:in-hand=in_hand
                aria-selected=(value.get_untracked() == Some(day)).to_string()
                aria-label=move || day.written(i18n.get_locale())
                disabled=move || !allowed(day)
                on:click=move |_| draft.set(day)
                on:dblclick=move |_| {
                    draft.set(day);
                    confirm.run(());
                }
            >
                {format!("{:02}", day.day)}
            </button>
        }
    };

    view! {
        <div class="date-grid" role="grid" node_ref=grid on:keydown=keydown>
            <div class="date-week" role="row">
                {(0..7u32)
                    .map(|weekday| {
                        view! {
                            <span role="columnheader" class:sunday=weekday == 6>
                                {move || weekday_name(i18n.get_locale(), weekday)}
                            </span>
                        }
                    })
                    .collect_view()}
            </div>
            {move || {
                let shown = draft.get();
                let today = today();
                sheet(shown)
                    .chunks(7)
                    .map(|week| {
                        let days = week.iter().map(|day| day_cell(*day, shown, today)).collect_view();
                        view! { <div class="date-week" role="row">{days}</div> }
                    })
                    .collect_view()
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_move_by_day_week_and_month() {
        let day = Date {
            year: 2025,
            month: 1,
            day: 31,
        };
        let at = |key| moved(day, key).map(Date::iso);
        assert_eq!(at("ArrowRight").as_deref(), Some("2025-02-01"));
        assert_eq!(at("ArrowUp").as_deref(), Some("2025-01-24"));
        assert_eq!(at("PageDown").as_deref(), Some("2025-02-28"));
        assert_eq!(at("Tab"), None);
    }
}
