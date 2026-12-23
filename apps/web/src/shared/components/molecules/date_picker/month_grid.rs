//! The twelve months of a year, three to a row; picking one goes to its
//! days.

use leptos::html::Div;
use leptos::prelude::*;

use super::calendar::{View, month_after, shifted, step_of_key, today};
use super::focus::focus_cell;
use crate::i18n::{t_string, use_i18n};
use crate::shared::i18n::{Date, month_name};

#[component]
pub(super) fn MonthGrid(
    draft: RwSignal<Date>,
    view: RwSignal<View>,
    latest: Signal<Option<Date>>,
    grid: NodeRef<Div>,
) -> impl IntoView {
    let i18n = use_i18n();
    let index = |month: u32| i32::try_from(month).unwrap_or(1);
    let go = move |month: i32| {
        draft.update(|day| *day = shifted(*day, month - index(day.month)));
    };
    let pick = move |month: i32| {
        go(month);
        view.set(View::Days);
    };
    let keydown = move |event: leptos::ev::KeyboardEvent| {
        let month = index(draft.get_untracked().month);

        if event.key() == "Enter" {
            event.prevent_default();
            pick(month);
        } else if let Some(step) = step_of_key(&event.key(), 3) {
            event.prevent_default();
            go(month + step);
            focus_cell(grid, draft.get_untracked().month.to_string());
        }
    };
    let now = today();

    view! {
        <div
            class="date-cells months"
            role="grid"
            aria-label=move || t_string!(i18n, dates.picker.month)
            node_ref=grid
            on:keydown=keydown
        >
            {move || {
                let in_hand = draft.get();
                (1..=12u32)
                    .map(|month| {
                        let cell = Date { month, day: 1, ..in_hand };
                        view! {
                            <button
                                type="button"
                                role="gridcell"
                                class="date-cell"
                                class:in-hand=month == in_hand.month
                                class:today=now.is_some_and(|now| (now.year, now.month) == (cell.year, month))
                                data-cell=month
                                tabindex=if month == in_hand.month { "0" } else { "-1" }
                                disabled=move || month_after(cell, latest.get())
                                on:click=move |_| pick(index(month))
                            >
                                {move || month_name(i18n.get_locale(), month)}
                            </button>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}
