use leptos::prelude::*;

use super::scale::{WIDTH, x};
use crate::features::audience::Series;
use crate::i18n::{t_string, use_i18n};

/// The figures of the picked day, above the chart; read aloud as it moves.
#[component]
pub(super) fn TrafficTip(series: Memo<Series>, picked: RwSignal<Option<usize>>) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <div class="chart-tip" class:on=move || picked.get().is_some() role="status" aria-live="polite">
            {move || {
                picked.get().and_then(|index| {
                    let series = series.read();
                    let day = *series.days.get(index)?;
                    let left = (x(index, series.days.len()) / WIDTH * 100.0).clamp(14.0, 86.0);
                    let locale = i18n.get_locale();
                    Some(view! {
                        <div class="tip-body" style=format!("left: {left:.1}%")>
                            <p class="t-date">{day.day.written(locale)}</p>
                            <p class="t-val">
                                {day.visits}
                                <small>{move || t_string!(i18n, admin.dashboard.audience.tip_visits)}</small>
                            </p>
                            <p class="t-row">
                                <i class="note"></i>
                                {move || t_string!(i18n, admin.dashboard.audience.tip_views, count = day.views)}
                            </p>
                            {(day.reads > 0).then(|| view! {
                                <p class="t-row">
                                    <i class="read"></i>
                                    {move || t_string!(i18n, admin.dashboard.audience.tip_reads, count = day.reads)}
                                </p>
                            })}
                        </div>
                    })
                })
            }}
        </div>
    }
}
