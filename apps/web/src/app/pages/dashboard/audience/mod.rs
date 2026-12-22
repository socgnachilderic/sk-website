//! How the public site is read over a period the owner picks: figures,
//! visits per day, sources, pages and hours. Counted in UTC, drawn in the
//! browser's own days and hours.

mod bars;
mod hours;
mod kpis;
mod range;
mod spark;
mod toggle;
mod traffic;

use leptos::prelude::*;

use self::bars::{Pages, Sources};
use self::hours::Hours;
use self::kpis::Kpis;
use self::range::RangeRow;
use self::traffic::Traffic;
use crate::features::audience::{Series, TrafficView, fetch_traffic};
use crate::i18n::{t_string, use_i18n};
use crate::shared::error::AppError;
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Moment;

/// The periods the owner can pick, in days.
const RANGES: [u16; 3] = [7, 30, 90];

/// The traffic over the period picked, and that period in days. Made with
/// the page, before any of its data is awaited: a resource made inside a
/// resolved `Suspend` is not always found again while hydrating.
#[derive(Clone, Copy)]
pub(super) struct TrafficReading {
    days: RwSignal<u16>,
    traffic: Resource<Result<TrafficView, AppError>>,
}

impl TrafficReading {
    pub(super) fn new() -> Self {
        let i18n = use_i18n();
        let days = RwSignal::new(RANGES[1]);
        let traffic = Resource::new(
            move || (i18n.get_locale(), days.get()),
            |(lang, days)| fetch_traffic(lang, days),
        );
        Self { days, traffic }
    }
}

#[component]
pub(super) fn Audience(reading: TrafficReading, visits: Vec<Moment>, now: Moment) -> impl IntoView {
    let i18n = use_i18n();
    let TrafficReading { days, traffic } = reading;
    let hydrated = use_hydrated();
    let visits = StoredValue::new(visits);

    view! {
        <RangeRow days now />
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match traffic.await {
                    Ok(traffic) => {
                        let (sources, pages) = (traffic.sources.clone(), traffic.pages.clone());
                        let series = Memo::new(move |_| {
                            Series::of(&traffic, &visits.read_value(), days.get(), now, hydrated.get())
                        });
                        view! {
                            <Kpis series />
                            <div class="board audience">
                                <Traffic series />
                                <Hours series />
                                <Sources sources />
                                <Pages pages />
                            </div>
                        }
                            .into_any()
                    }
                    Err(_) => {
                        view! {
                            <p class="card empty-card" role="alert">
                                {move || t_string!(i18n, admin.dashboard.failed)}
                            </p>
                        }
                            .into_any()
                    }
                }
            })}
        </Transition>
    }
}
