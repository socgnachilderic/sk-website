use leptos::prelude::*;
use leptos_icons::Icon;

use super::RANGES;
use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::{Date, Moment};

/// The period's chips, its dates and what the measure never keeps.
#[component]
pub(super) fn RangeRow(days: RwSignal<u16>, now: Moment) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let note = move || {
        let today = now.shown(hydrated.get()).day;
        let first = Date::from_epoch_days(today.epoch_days() - i64::from(days.get()) + 1);
        let locale = i18n.get_locale();
        t_string!(
            i18n,
            admin.dashboard.audience.range_note,
            from = first.written(locale),
            to = today.written(locale)
        )
        .to_string()
    };

    view! {
        <div class="range-row">
            <div class="range-chips" role="group" aria-label=move || t_string!(i18n, admin.dashboard.audience.range_label)>
                {RANGES
                    .into_iter()
                    .map(|count| {
                        view! {
                            <button
                                class="range-chip"
                                type="button"
                                aria-pressed=move || (days.get() == count).to_string()
                                on:click=move |_| days.set(count)
                            >
                                {move || t_string!(i18n, admin.dashboard.audience.days, count = count)}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <span class="range-note">{note}</span>
            <span class="spacer"></span>
            <span class="privacy">
                <Icon icon=icondata_lu::LuShieldCheck />
                {move || t_string!(i18n, admin.dashboard.audience.privacy)}
            </span>
        </div>
    }
}
