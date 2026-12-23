//! A day picked on a calendar sheet that shows, in turn, a page of years,
//! the months of a year and the days of a month: the caption switches
//! between them and its arrows turn the pages. The day in hand sits on a
//! tear-off calendar tile, Sundays are in vermilion and today is underlined
//! in pencil. Arrows move through the cells, Page Up and Page Down by month,
//! Enter picks, Escape closes. A birth date starts from the years.

mod calendar;
mod caption;
mod day_grid;
mod focus;
mod month_grid;
mod panel;
mod year_grid;

use leptos::html::{Button, Div};
use leptos::prelude::*;

use super::super::atoms::CalendarTile;
use crate::i18n::{t_string, use_i18n};
use crate::shared::browser;
use crate::shared::i18n::Date;
pub(crate) use calendar::today;
use calendar::{View, cell_key, shifted};
use focus::focus_cell;
use panel::CalendarPanel;

/// About how tall the open sheet is, to tell whether it fits under its field.
const PANEL_HEIGHT: f64 = 470.0;

#[component]
pub(crate) fn DatePicker(
    #[prop(into)] id: String,
    value: RwSignal<Option<Date>>,
    /// The last day that can be picked.
    #[prop(into)]
    latest: Signal<Option<Date>>,
    /// When nothing is picked yet, the sheet opens this many years before
    /// `latest`.
    #[prop(default = 0)]
    opens_years_back: i32,
    /// When nothing is picked yet, the sheet opens on the years, as a birth
    /// date asks.
    #[prop(optional)]
    years_first: bool,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(optional)] described_by: Option<&'static str>,
) -> impl IntoView {
    let i18n = use_i18n();
    let open = RwSignal::new(false);
    let above = RwSignal::new(false);
    let view = RwSignal::new(View::Days);
    // The day in hand while the sheet is open.
    let draft = RwSignal::new(Date {
        year: 2000,
        month: 1,
        day: 1,
    });
    let field = NodeRef::<Button>::new();
    let grid = NodeRef::<Div>::new();
    let panel = format!("{id}-calendar");

    let cell_in_hand = move || cell_key(draft.get_untracked(), view.get_untracked());
    let close = Callback::new(move |()| {
        open.set(false);

        if let Some(field) = field.get_untracked() {
            let _ = field.focus();
        }
    });
    let show = move |_| {
        let picked = value.get_untracked();
        let start = picked.or_else(|| {
            latest
                .get_untracked()
                .map(|latest| shifted(latest, -12 * opens_years_back))
        });

        if let Some(start) = start {
            draft.set(start);
        }

        view.set(if picked.is_none() && years_first {
            View::Years
        } else {
            View::Days
        });
        above.set(
            field
                .get_untracked()
                .is_some_and(|field| browser::opens_above(&field, PANEL_HEIGHT)),
        );
        open.set(true);
        focus_cell(grid, cell_in_hand());
    };
    // A new view takes the focus to its cell in hand.
    Effect::new(move |previous: Option<View>| {
        let shown = view.get();

        if previous.is_some_and(|previous| previous != shown) {
            focus_cell(grid, cell_in_hand());
        }

        shown
    });
    let confirm = Callback::new(move |()| {
        let day = draft.get_untracked();

        if latest
            .get_untracked()
            .is_none_or(|latest| day.epoch_days() <= latest.epoch_days())
        {
            value.set(Some(day));
            close.run(());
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
                node_ref=field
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
                <CalendarPanel
                    id=panel.clone()
                    draft
                    view
                    value
                    latest
                    grid
                    above
                    close
                    confirm
                />
            </Show>
        </div>
    }
}
