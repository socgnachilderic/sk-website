//! The open calendar: its title and tile, the caption, the cells of the view
//! shown, and the way out, cancelled or confirmed.

use leptos::html::Div;
use leptos::prelude::*;

use super::super::super::atoms::CalendarTile;
use super::calendar::View;
use super::caption::Caption;
use super::day_grid::DayGrid;
use super::month_grid::MonthGrid;
use super::year_grid::YearGrid;
use crate::i18n::{t_string, use_i18n};
use crate::shared::i18n::Date;

#[component]
pub(super) fn CalendarPanel(
    id: String,
    draft: RwSignal<Date>,
    view: RwSignal<View>,
    value: RwSignal<Option<Date>>,
    latest: Signal<Option<Date>>,
    grid: NodeRef<Div>,
    above: RwSignal<bool>,
    /// Closes the calendar, the field taking the focus back.
    close: Callback<()>,
    /// Picks the day in hand, if it can be.
    confirm: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let allowed = move || {
        let day = draft.get();
        latest
            .get()
            .is_none_or(|latest| day.epoch_days() <= latest.epoch_days())
    };
    let cells = move || match view.get() {
        View::Days => view! { <DayGrid draft value latest grid confirm /> }.into_any(),
        View::Months => view! { <MonthGrid draft view latest grid /> }.into_any(),
        View::Years => view! { <YearGrid draft view latest grid /> }.into_any(),
    };

    view! {
        <div class="date-backdrop" on:click=move |_| close.run(())></div>
        <div
            id=id
            class="date-panel"
            class:above=move || above.get()
            role="dialog"
            aria-label=move || t_string!(i18n, dates.picker.title)
            on:keydown=move |event| {
                if event.key() == "Escape" {
                    event.prevent_default();
                    close.run(());
                }
            }
        >
            <header class="date-panel-head">
                <p class="date-panel-title">{move || t_string!(i18n, dates.picker.title)}</p>
                <CalendarTile day=Signal::derive(move || Some(draft.get().day)) large=true />
            </header>
            <Caption draft view />
            <div class="date-view">{cells}</div>
            <footer class="date-panel-foot">
                <button type="button" class="btn btn-ghost btn-sm" on:click=move |_| close.run(())>
                    {move || t_string!(i18n, dates.picker.cancel)}
                </button>
                <button
                    type="button"
                    class="btn btn-sm"
                    disabled=move || !allowed()
                    on:click=move |_| confirm.run(())
                >
                    {move || t_string!(i18n, dates.picker.confirm)}
                </button>
            </footer>
        </div>
    }
}
