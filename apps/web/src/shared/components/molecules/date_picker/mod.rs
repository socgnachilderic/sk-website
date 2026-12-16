//! A day picked on a calendar sheet: the month and the year as two lists, a
//! week from Monday, Sundays in vermilion, today underlined in pencil, and
//! the day in hand on a tear-off calendar tile. Arrows move by day and week,
//! Page Up and Page Down by month, Enter picks, Escape closes.

mod calendar;
mod day_grid;
mod month_year;

use leptos::html::Div;
use leptos::prelude::*;

use super::super::atoms::CalendarTile;
use crate::i18n::{t_string, use_i18n};
use crate::shared::i18n::Date;
use calendar::shifted;
pub(crate) use calendar::today;
use day_grid::DayGrid;
use month_year::MonthYearLists;

#[component]
pub(crate) fn DatePicker(
    id: &'static str,
    value: RwSignal<Option<Date>>,
    /// The last day that can be picked.
    #[prop(into)]
    latest: Signal<Option<Date>>,
    /// How many years back the year list goes from `latest`.
    #[prop(default = 100)]
    years: i32,
    /// When nothing is picked yet, the sheet opens on January this many
    /// years before `latest`.
    #[prop(default = 0)]
    opens_years_back: i32,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(optional)] described_by: Option<&'static str>,
) -> impl IntoView {
    let i18n = use_i18n();
    let open = RwSignal::new(false);
    // The day in hand while the sheet is open.
    let draft = RwSignal::new(Date {
        year: 2000,
        month: 1,
        day: 1,
    });
    let grid = NodeRef::<Div>::new();
    let panel = format!("{id}-calendar");

    let allowed = Signal::derive(move || {
        let day = draft.get();
        latest
            .get()
            .is_none_or(|latest| day.epoch_days() <= latest.epoch_days())
    });
    let show = move |_| {
        let start = value.get_untracked().or_else(|| {
            latest.get_untracked().map(|latest| {
                shifted(
                    Date {
                        month: 1,
                        day: 1,
                        ..latest
                    },
                    -12 * opens_years_back,
                )
            })
        });
        if let Some(start) = start {
            draft.set(start);
        }
        open.set(true);
        day_grid::focus_day(grid, draft);
    };
    let confirm = Callback::new(move |()| {
        if allowed.get_untracked() {
            value.set(Some(draft.get_untracked()));
            open.set(false);
        }
    });
    let written = move || value.get().map(|day| day.written(i18n.get_locale()));

    view! {
        <div class="date-picker" class:open=move || open.get()>
            <button
                id=id
                type="button"
                class="date-field"
                class:empty=move || value.with(Option::is_none)
                aria-haspopup="dialog"
                aria-expanded=move || open.get().to_string()
                aria-controls=panel.clone()
                aria-invalid=move || invalid.get().then_some("true")
                aria-describedby=described_by
                disabled=disabled
                on:click=show
            >
                <span>
                    {move || {
                        written().unwrap_or_else(|| t_string!(i18n, dates.picker.placeholder).to_owned())
                    }}
                </span>
                <CalendarTile day=Signal::derive(move || value.get().map(|day| day.day)) />
            </button>
            <Show when=move || open.get()>
                <div class="date-backdrop" on:click=move |_| open.set(false)></div>
                <div
                    id=panel.clone()
                    class="date-panel"
                    role="dialog"
                    aria-label=move || t_string!(i18n, dates.picker.title)
                    on:keydown=move |event| {
                        if event.key() == "Escape" {
                            event.prevent_default();
                            open.set(false);
                        }
                    }
                >
                    <header class="date-panel-head">
                        <p class="date-panel-title">{move || t_string!(i18n, dates.picker.title)}</p>
                        <CalendarTile day=Signal::derive(move || Some(draft.get().day)) large=true />
                        <MonthYearLists draft latest years />
                    </header>
                    <DayGrid draft value latest grid confirm />
                    <footer class="date-panel-foot">
                        <button type="button" class="btn btn-ghost btn-sm" on:click=move |_| open.set(false)>
                            {move || t_string!(i18n, dates.picker.cancel)}
                        </button>
                        <button
                            type="button"
                            class="btn btn-sm"
                            disabled=move || !allowed.get()
                            on:click=move |_| confirm.run(())
                        >
                            {move || t_string!(i18n, dates.picker.confirm)}
                        </button>
                    </footer>
                </div>
            </Show>
        </div>
    }
}
