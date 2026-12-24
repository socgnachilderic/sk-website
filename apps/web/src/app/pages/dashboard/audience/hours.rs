use leptos::prelude::*;

use super::toggle::ViewToggle;
use crate::features::audience::Series;
use crate::i18n::{t_string, use_i18n};

/// Height of the tallest column, in the view box's units.
const TALL: f64 = 96.0;

/// Pages read per hour of the reader's day, in the owner's own time: when
/// to post, when an application is likely read.
#[component]
pub(super) fn Hours(series: Memo<Series>) -> impl IntoView {
    let i18n = use_i18n();
    let table = RwSignal::new(false);
    let hours = move || series.read().hours;
    let take = move || {
        let hours = hours();
        let (busiest, views) = hours
            .iter()
            .enumerate()
            .max_by_key(|(hour, views)| (**views, std::cmp::Reverse(*hour)))
            .map_or((0, 0), |(hour, views)| (hour, *views));

        if views == 0 {
            t_string!(i18n, admin.dashboard.audience.empty).to_owned()
        } else {
            t_string!(i18n, admin.dashboard.audience.hours_take, hour = busiest).to_string()
        }
    };
    let chart = move || {
        let hours = hours();
        let most = hours.iter().copied().max().unwrap_or(0).max(1);
        view! {
            <div class="chart hours" role="img" aria-label=move || t_string!(i18n, admin.dashboard.audience.hours_label)>
                <svg viewBox="0 0 240 124" aria-hidden="true">
                    {hours
                        .iter()
                        .enumerate()
                        .map(|(hour, views)| {
                            #[allow(clippy::cast_precision_loss, reason = "an hour of the day")]
                            let left = hour as f64 * 10.0;
                            let height = (f64::from(*views) / f64::from(most) * TALL).max(1.5);
                            view! {
                                <rect class:none={*views == 0} x=left + 1.5 y=TALL - height + 4.0 width="7" height=height rx="2">
                                    <title>{format!("{hour:02}:00 · {views}")}</title>
                                </rect>
                            }
                        })
                        .collect_view()}
                    {[0, 6, 12, 18].map(|hour| view! { <text x=f64::from(hour) * 10.0 + 5.0 y="120" text-anchor="middle">{format!("{hour:02}")}</text> }).collect_view()}
                </svg>
            </div>
        }
    };

    view! {
        <section class="card chart-card hours-card" aria-labelledby="hours-title">
            <div class="card-head">
                <div class="ch-title">
                    <h2 id="hours-title">{move || t_string!(i18n, admin.dashboard.audience.hours)}</h2>
                    <p class="takeaway">{take}</p>
                </div>
                <ViewToggle table />
            </div>
            <Show when=move || table.get() fallback=chart>
                <div class="chart-table">
                    <table>
                        <thead>
                            <tr>
                                <th scope="col">{move || t_string!(i18n, admin.dashboard.audience.hour)}</th>
                                <th scope="col" class="num">{move || t_string!(i18n, admin.dashboard.audience.views)}</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || hours().iter().enumerate().map(|(hour, views)| view! {
                                <tr><th scope="row">{format!("{hour:02}:00")}</th><td class="num">{*views}</td></tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            </Show>
        </section>
    }
}
