use leptos::prelude::*;

use crate::features::audience::Series;
use crate::i18n::{t_string, use_i18n};

/// The chart's figures, day by day, the latest first.
#[component]
pub(super) fn TrafficTable(series: Memo<Series>) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <div class="chart-table">
            <table>
                <thead>
                    <tr>
                        <th scope="col">{move || t_string!(i18n, admin.dashboard.audience.day)}</th>
                        <th scope="col" class="num">{move || t_string!(i18n, admin.dashboard.audience.visits)}</th>
                        <th scope="col" class="num">{move || t_string!(i18n, admin.dashboard.audience.views)}</th>
                        <th scope="col" class="num">{move || t_string!(i18n, admin.dashboard.audience.reads)}</th>
                    </tr>
                </thead>
                <tbody>
                    {move || {
                        let locale = i18n.get_locale();
                        series
                            .read()
                            .days
                            .iter()
                            .rev()
                            .map(|day| {
                                view! {
                                    <tr>
                                        <th scope="row">{day.day.written(locale)}</th>
                                        <td class="num">{day.visits}</td>
                                        <td class="num">{day.views}</td>
                                        <td class="num">{day.reads}</td>
                                    </tr>
                                }
                            })
                            .collect_view()
                    }}
                </tbody>
            </table>
        </div>
    }
}
