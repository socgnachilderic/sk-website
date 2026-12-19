use leptos::ev::KeyboardEvent;
use leptos::prelude::*;

use super::scale::{BASE, DATES, HEIGHT, LANE, WIDTH, dated, left, right, step, top, x, y};
use super::tip::TrafficTip;
use crate::app::pages::dashboard::todo::short;
use crate::features::audience::Series;
use crate::i18n::{t_string, use_i18n};

/// The line of visits per day; a day is picked by pointer or by arrows, and
/// its figures show in a tip.
#[component]
pub(super) fn TrafficChart(series: Memo<Series>) -> impl IntoView {
    let i18n = use_i18n();
    let picked = RwSignal::new(None::<usize>);
    let count = move || series.read().days.len();
    let scale = Memo::new(move |_| {
        top(series
            .read()
            .days
            .iter()
            .map(|day| day.visits)
            .max()
            .unwrap_or(0))
    });
    let place =
        move |index: usize, value: u32| (x(index, count()), y(f64::from(value), scale.get()));
    let line = move || {
        series
            .read()
            .days
            .iter()
            .enumerate()
            .map(|(index, day)| {
                let (x, y) = place(index, day.visits);
                format!("{x:.1},{y:.1}")
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let area = move || {
        format!(
            "{:.1},{BASE} {} {:.1},{BASE}",
            x(0, count()),
            line(),
            x(count().saturating_sub(1), count())
        )
    };
    let mean = move || {
        let series = series.read();
        #[allow(
            clippy::cast_precision_loss,
            reason = "a period has at most a few hundred days"
        )]
        let mean = f64::from(series.total().visits) / series.days.len().max(1) as f64;
        y(mean, scale.get())
    };
    let keys = move |event: KeyboardEvent| {
        let last = count().saturating_sub(1);
        let next = match (event.key().as_str(), picked.get()) {
            ("ArrowRight", Some(index)) => Some((index + 1).min(last)),
            ("ArrowLeft", Some(index)) => Some(index.saturating_sub(1)),
            ("ArrowRight" | "ArrowLeft" | "End", None) | ("End", _) => Some(last),
            ("Home", _) => Some(0),
            ("Escape", _) => None,
            _ => return,
        };
        event.prevent_default();
        picked.set(next);
    };

    view! {
        <div
            class="chart"
            tabindex="0"
            role="group"
            aria-label=move || t_string!(i18n, admin.dashboard.audience.traffic_label)
            aria-describedby="traffic-take"
            on:keydown=keys
            on:blur=move |_| picked.set(None)
        >
            <svg viewBox=format!("0 0 {WIDTH} {HEIGHT}") aria-hidden="true" on:mouseleave=move |_| picked.set(None)>
                <Ticks scale />
                <polygon class="wash" points=area />
                <line class="mean" x1=left() x2=right() y1=mean y2=mean />
                <polyline class="line" points=line />
                <Marks series scale picked />
            </svg>
            <TrafficTip series picked />
        </div>
    }
}

/// The scale's lines and numbers: zero, the middle and the top.
#[component]
fn Ticks(scale: Memo<u32>) -> impl IntoView {
    move || {
        let top = scale.get();
        [0, top / 2, top]
            .into_iter()
            .map(|tick| {
                let at = y(f64::from(tick), top);
                view! {
                    <line class="grid" x1=left() x2=right() y1=at y2=at />
                    <text x=left() - 8.0 y=at + 4.0 text-anchor="end">{tick}</text>
                }
            })
            .collect_view()
    }
}

/// The dates, the recruiters' readings, the picked day's cross and the
/// targets that pick a day.
#[component]
fn Marks(series: Memo<Series>, scale: Memo<u32>, picked: RwSignal<Option<usize>>) -> impl IntoView {
    let count = move || series.read().days.len();
    let place =
        move |index: usize, value: u32| (x(index, count()), y(f64::from(value), scale.get()));

    view! {
                {move || {
            let days = series.read().days.clone();
            let count = days.len();
            dated(count)
                .into_iter()
                .filter_map(|index| days.get(index).map(|day| (index, day.day)))
                .map(|(index, day)| view! { <text x=x(index, count) y=DATES text-anchor="middle">{short(day)}</text> })
                .collect_view()
        }}
        {move || {
            let days = series.read().days.clone();
            let count = days.len();
            days.iter()
                .enumerate()
                .filter(|(_, day)| day.reads > 0)
                .map(|(index, _)| view! { <circle class="read" cx=x(index, count) cy=LANE r="5" /> })
                .collect_view()
        }}
        {move || {
            picked.get().and_then(|index| {
                let day = *series.read().days.get(index)?;
                let (cx, cy) = place(index, day.visits);
                Some(view! {
                    <line class="cross" x1=cx x2=cx y1=y(f64::from(scale.get()), scale.get()) y2=BASE />
                    <circle class="dot" cx=cx cy=cy r="5" />
                })
            })
        }}
        {move || {
            let count = count();
            let width = step(count);
            (0..count)
                .map(|index| {
                    view! {
                        <rect
                            class="hit"
                            x=x(index, count) - width / 2.0
                            y="0"
                            width=width
                            height=HEIGHT
                            on:mouseenter=move |_| picked.set(Some(index))
                        />
                    }
                })
                .collect_view()
        }}
    }
}
