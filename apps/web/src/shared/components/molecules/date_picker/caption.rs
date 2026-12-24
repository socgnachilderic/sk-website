//! The caption of the sheet: what it shows, between the arrows that turn its
//! pages. The caption itself switches to the years, then back to the days.

use icondata_lu::{LuChevronDown, LuChevronLeft, LuChevronRight};
use leptos::prelude::*;
use leptos_icons::Icon;

use super::calendar::{View, YEARS_PER_PAGE, first_of_page, shifted};
use crate::i18n::{t_string, use_i18n};
use crate::shared::i18n::{Date, month_name};

#[component]
pub(super) fn Caption(draft: RwSignal<Date>, view: RwSignal<View>) -> impl IntoView {
    let i18n = use_i18n();
    let label = move || {
        let day = draft.get();

        match view.get() {
            View::Days => format!("{} {}", month_name(i18n.get_locale(), day.month), day.year),
            View::Months => day.year.to_string(),
            View::Years => {
                let first = first_of_page(day.year);
                format!("{first} – {}", first + YEARS_PER_PAGE - 1)
            }
        }
    };
    let turn = move |forward: bool| {
        let months = match view.get_untracked() {
            View::Days => 1,
            View::Months => 12,
            View::Years => 12 * YEARS_PER_PAGE,
        };

        draft.update(|day| *day = shifted(*day, if forward { months } else { -months }));
    };
    let switch = move |_| {
        view.update(|view| {
            *view = if *view == View::Days {
                View::Years
            } else {
                View::Days
            };
        });
    };

    view! {
        <div class="date-caption">
            <button
                type="button"
                class="date-turn"
                aria-label=move || t_string!(i18n, dates.picker.previous)
                on:click=move |_| turn(false)
            >
                <Icon icon=LuChevronLeft />
            </button>
            <button
                type="button"
                class="date-switch"
                class:open=move || view.get() != View::Days
                aria-live="polite"
                on:click=switch
            >
                <span>{label}</span>
                <Icon icon=LuChevronDown />
            </button>
            <button
                type="button"
                class="date-turn"
                aria-label=move || t_string!(i18n, dates.picker.next)
                on:click=move |_| turn(true)
            >
                <Icon icon=LuChevronRight />
            </button>
        </div>
    }
}
