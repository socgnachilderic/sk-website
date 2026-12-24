use leptos::prelude::*;
use leptos_icons::Icon;

use super::spark::Spark;
use crate::features::audience::{DayPoint, Series};
use crate::i18n::{Locale, t_string, td_string, use_i18n};

/// How a figure moved against the period before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    Up(u32),
    Down(u32),
    Flat,
    /// Nothing before to compare with.
    New,
    /// Nothing now nor before.
    None,
}

impl Change {
    fn between(now: f64, before: f64) -> Self {
        if before <= 0.0 {
            return if now > 0.0 { Self::New } else { Self::None };
        }

        let percent = ((now - before) / before * 100.0).round();
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a rounded percentage, made positive first"
        )]
        let size = percent.abs().min(9_999.0) as u32;

        match percent {
            value if value >= 1.0 => Self::Up(size),
            value if value <= -1.0 => Self::Down(size),
            _ => Self::Flat,
        }
    }
}

/// The four figures of the period, each with its line and its change.
#[component]
pub(super) fn Kpis(series: Memo<Series>) -> impl IntoView {
    let i18n = use_i18n();
    let line = move |pick: fn(&DayPoint) -> f64| {
        Signal::derive(move || series.read().days.iter().map(pick).collect::<Vec<f64>>())
    };
    let depth = |point: &DayPoint| {
        if point.visits == 0 {
            0.0
        } else {
            f64::from(point.views) / f64::from(point.visits)
        }
    };
    let figure = move |pick: fn(&DayPoint) -> f64| {
        Signal::derive(move || {
            let series = series.read();
            (pick(&series.total()), pick(&series.before))
        })
    };

    view! {
        <ul class="kpis" aria-label=move || t_string!(i18n, admin.dashboard.audience.kpis_label)>
            <Kpi label=|locale| td_string!(locale, admin.dashboard.audience.visits) figure=figure(|p| f64::from(p.visits)) line=line(|p| f64::from(p.visits)) />
            <Kpi label=|locale| td_string!(locale, admin.dashboard.audience.views) figure=figure(|p| f64::from(p.views)) line=line(|p| f64::from(p.views)) />
            <Kpi label=|locale| td_string!(locale, admin.dashboard.audience.reads) figure=figure(|p| f64::from(p.reads)) line=line(|p| f64::from(p.reads)) accent=true />
            <Kpi label=|locale| td_string!(locale, admin.dashboard.audience.depth) figure=figure(depth) line=line(depth) decimal=true />
        </ul>
    }
}

#[component]
fn Kpi(
    label: fn(Locale) -> &'static str,
    /// The period's figure and the one before.
    figure: Signal<(f64, f64)>,
    line: Signal<Vec<f64>>,
    #[prop(optional)] accent: bool,
    #[prop(optional)] decimal: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let value = move || {
        let (now, _) = figure.get();

        if decimal {
            crate::app::pages::format::decimal(i18n.get_locale(), now)
        } else {
            format!("{now:.0}")
        }
    };
    let change = move || {
        let (now, before) = figure.get();
        Change::between(now, before)
    };
    let delta = move || {
        let (class, icon, text) = match change() {
            Change::Up(size) => (
                "k-delta up",
                Some(icondata_lu::LuArrowUpRight),
                format!("+{size}\u{a0}%"),
            ),
            Change::Down(size) => (
                "k-delta down",
                Some(icondata_lu::LuArrowDownRight),
                format!("−{size}\u{a0}%"),
            ),
            Change::Flat => ("k-delta flat", None, "=".to_owned()),
            Change::New => (
                "k-delta flat",
                None,
                t_string!(i18n, admin.dashboard.audience.fresh).to_owned(),
            ),
            Change::None => ("k-delta flat", None, "—".to_owned()),
        };

        view! {
            <span class=class>
                <b>{icon.map(|icon| view! { <Icon icon /> })} {text}</b>
                <span class="vs">{move || t_string!(i18n, admin.dashboard.audience.versus)}</span>
            </span>
        }
    };

    view! {
        <li class="kpi">
            <span class="k-label">{move || label(i18n.get_locale())}</span>
            <span class="k-value">{value}</span>
            {delta}
            <Spark values=line accent />
        </li>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_told_against_the_period_before() {
        assert_eq!(Change::between(12.0, 10.0), Change::Up(20));
        assert_eq!(Change::between(5.0, 10.0), Change::Down(50));
        assert_eq!(Change::between(10.0, 10.0), Change::Flat);
        assert_eq!(Change::between(3.0, 0.0), Change::New);
        assert_eq!(Change::between(0.0, 0.0), Change::None);
    }
}
