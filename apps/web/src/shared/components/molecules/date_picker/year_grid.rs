//! A page of twenty years, four to a row; picking one goes to its months.

use leptos::html::Div;
use leptos::prelude::*;

use super::calendar::{View, YEARS_PER_PAGE, first_of_page, shifted, step_of_key, today};
use super::focus::focus_cell;
use crate::i18n::{t_string, use_i18n};
use crate::shared::i18n::Date;

#[component]
pub(super) fn YearGrid(
    draft: RwSignal<Date>,
    view: RwSignal<View>,
    latest: Signal<Option<Date>>,
    grid: NodeRef<Div>,
) -> impl IntoView {
    let i18n = use_i18n();
    let allowed = move |year: i32| latest.get().is_none_or(|latest| year <= latest.year);
    let go = move |year: i32| {
        draft.update(|day| *day = shifted(*day, (year - day.year) * 12));
    };
    let pick = move |year: i32| {
        go(year);
        view.set(View::Months);
    };
    let keydown = move |event: leptos::ev::KeyboardEvent| {
        let year = draft.get_untracked().year;

        if event.key() == "Enter" {
            event.prevent_default();
            pick(year);
        } else if let Some(step) = step_of_key(&event.key(), 4) {
            event.prevent_default();
            go(year + step);
            focus_cell(grid, (year + step).to_string());
        }
    };
    let this_year = today().map(|day| day.year);

    view! {
        <div
            class="date-cells years"
            role="grid"
            aria-label=move || t_string!(i18n, dates.picker.year)
            node_ref=grid
            on:keydown=keydown
        >
            {move || {
                let in_hand = draft.get().year;
                (first_of_page(in_hand)..first_of_page(in_hand) + YEARS_PER_PAGE)
                    .map(|year| {
                        view! {
                            <button
                                type="button"
                                role="gridcell"
                                class="date-cell"
                                class:in-hand=year == in_hand
                                class:today=this_year == Some(year)
                                data-cell=year
                                tabindex=if year == in_hand { "0" } else { "-1" }
                                disabled=move || !allowed(year)
                                on:click=move |_| pick(year)
                            >
                                {year}
                            </button>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}
