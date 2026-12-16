//! The month and the year of the sheet, as two lists.

use leptos::prelude::*;

use super::calendar::shifted;
use crate::i18n::{t_string, use_i18n};
use crate::shared::i18n::{Date, month_name};

/// Moves the day in hand to another month or year of the list.
#[component]
pub(super) fn MonthYearLists(
    draft: RwSignal<Date>,
    latest: Signal<Option<Date>>,
    /// How many years the year list goes back from `latest`.
    years: i32,
) -> impl IntoView {
    let i18n = use_i18n();
    let month_of = |month: u32| i32::try_from(month).unwrap_or(1);
    let years_listed = move || {
        let last = latest.get().map_or(draft.get().year, |latest| latest.year);
        (last - years..=last).rev().collect::<Vec<_>>()
    };

    view! {
        <div class="date-panel-lists">
            <select
                aria-label=move || t_string!(i18n, dates.picker.month)
                on:change=move |event| {
                    if let Ok(month) = event_target_value(&event).parse::<u32>() {
                        draft.update(|day| *day = shifted(*day, month_of(month) - month_of(day.month)));
                    }
                }
            >
                {move || {
                    let locale = i18n.get_locale();
                    let current = draft.get().month;
                    (1..=12u32)
                        .map(|month| {
                            view! {
                                <option value=month selected=month == current>
                                    {month_name(locale, month)}
                                </option>
                            }
                        })
                        .collect_view()
                }}
            </select>
            <select
                aria-label=move || t_string!(i18n, dates.picker.year)
                on:change=move |event| {
                    if let Ok(year) = event_target_value(&event).parse::<i32>() {
                        draft.update(|day| *day = shifted(*day, (year - day.year) * 12));
                    }
                }
            >
                {move || {
                    let current = draft.get().year;
                    years_listed()
                        .into_iter()
                        .map(|year| view! { <option value=year selected=year == current>{year}</option> })
                        .collect_view()
                }}
            </select>
        </div>
    }
}
