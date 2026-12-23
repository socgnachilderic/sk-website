//! Visits per day over the period: one line in ink, its average dashed,
//! the recruiters' readings stamped in vermilion on a lane under the dates.

mod chart;
mod scale;
mod table;
mod tip;

use leptos::prelude::*;

use self::chart::TrafficChart;
use self::table::TrafficTable;
use super::toggle::ViewToggle;
use crate::features::audience::Series;
use crate::i18n::{t_string, use_i18n};

#[component]
pub(super) fn Traffic(series: Memo<Series>) -> impl IntoView {
    let i18n = use_i18n();
    let table = RwSignal::new(false);
    let take = move || {
        let series = series.read();
        let visits = series.total().visits;

        if visits == 0 {
            return t_string!(i18n, admin.dashboard.audience.traffic_empty).to_owned();
        }

        #[allow(
            clippy::cast_precision_loss,
            reason = "a period has at most a few hundred days"
        )]
        let mean = f64::from(visits) / series.days.len().max(1) as f64;
        t_string!(
            i18n,
            admin.dashboard.audience.traffic_take,
            visits = visits,
            mean = crate::app::pages::format::decimal(i18n.get_locale(), mean)
        )
        .to_string()
    };

    view! {
        <section class="card chart-card traffic-card" aria-labelledby="traffic-title">
            <div class="card-head">
                <div class="ch-title">
                    <h2 id="traffic-title">{move || t_string!(i18n, admin.dashboard.audience.traffic)}</h2>
                    <p class="takeaway" id="traffic-take">{take}</p>
                </div>
                <ViewToggle table />
            </div>
            <Show when=move || table.get() fallback=move || view! { <TrafficChart series /> }>
                <TrafficTable series />
            </Show>
            <div class="chart-foot" aria-hidden="true">
                <span class="key"><i class="k-line"></i>{move || t_string!(i18n, admin.dashboard.audience.line)}</span>
                <span class="key"><i class="k-mean"></i>{move || t_string!(i18n, admin.dashboard.audience.mean)}</span>
                <span class="key"><i class="k-read"></i>{move || t_string!(i18n, admin.dashboard.audience.recruiter_read)}</span>
            </div>
        </section>
    }
}
