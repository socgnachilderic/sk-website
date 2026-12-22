//! The rule of an access: a line from the day of the invitation to the end
//! of the access, graduated every ten days, inked up to today, with a bead
//! on each day the recruiter read.

use leptos::prelude::*;

use crate::shared::i18n::Date;

/// The rule's length, in the drawing's units.
const WIDTH: f64 = 180.0;
/// Where the line runs.
const LINE: f64 = 13.0;

/// Where everything sits on a rule.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Rule {
    /// Days from the invitation to the end of the access.
    pub(super) span: i64,
    /// Days gone by, at most `span`.
    pub(super) elapsed: i64,
    /// Where today falls.
    pub(super) now: f64,
    /// A tick every ten days, the thirtieth ones longer.
    pub(super) ticks: Vec<(f64, bool)>,
    /// Where each day read falls.
    pub(super) visits: Vec<f64>,
}

impl Rule {
    pub(super) fn of(invited: Date, expires: Date, today: Date, read: &[Date]) -> Self {
        let start = invited.epoch_days();
        let span = (expires.epoch_days() - start).max(1);
        #[allow(
            clippy::cast_precision_loss,
            reason = "an access lasts at most a year: a few hundred days"
        )]
        let x =
            move |day: i64| (day.clamp(0, span) as f64 / span as f64 * WIDTH * 10.0).round() / 10.0;
        let elapsed = (today.epoch_days() - start).clamp(0, span);
        Self {
            span,
            elapsed,
            now: x(elapsed),
            ticks: (0..=span / 10).map(|k| (x(k * 10), k % 3 == 0)).collect(),
            visits: read.iter().map(|day| x(day.epoch_days() - start)).collect(),
        }
    }
}

/// The drawing of a rule; the words beside it say the same.
#[component]
pub(super) fn AccessRule(
    rule: Rule,
    /// The access still lasts.
    live: bool,
    /// It ends within the week.
    ending: bool,
) -> impl IntoView {
    let Rule {
        now, ticks, visits, ..
    } = rule;
    let last = visits.len().saturating_sub(1);
    view! {
        <svg class="access-rule" class:live=live class:ending=ending viewBox="0 0 180 22" aria-hidden="true">
            {ticks
                .into_iter()
                .map(|(x, major)| {
                    let length = if major { 5 } else { 3 };
                    view! { <path class="rule-tick" d=format!("M{x} {LINE}v{length}") /> }
                })
                .collect_view()}
            <path class="rule-base" d=format!("M0 {LINE}H{WIDTH}") />
            <path class="rule-run" d=format!("M0 {LINE}H{now}") />
            <path class="rule-stop" d="M0 8v10" />
            {if live {
                view! {
                    <path class="rule-stop" d=format!("M{WIDTH} 8v10") />
                    <path class="rule-now" d=format!("M{now} 3v15") />
                }
                    .into_any()
            } else {
                view! { <path class="rule-cut" d=format!("M{} 9l8 8M{} 9l-8 8", now - 4.0, now + 4.0) /> }.into_any()
            }}
            {visits
                .into_iter()
                .enumerate()
                .map(|(index, x)| view! { <circle class="rule-visit" class:latest={ index == last } cx=x cy=LINE r="3.2" /> })
                .collect_view()}
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(epoch_days: i64) -> Date {
        Date::from_epoch_days(epoch_days)
    }

    #[test]
    fn a_rule_measures_the_access_from_the_invitation() {
        let rule = Rule::of(day(100), day(160), day(115), &[day(101), day(115)]);

        assert_eq!(rule.span, 60);
        assert_eq!(rule.elapsed, 15);
        assert!((rule.now - 45.0).abs() < f64::EPSILON);
        assert_eq!(rule.ticks.len(), 7);
        assert_eq!(rule.ticks[3], (90.0, true));
        assert_eq!(rule.visits, [3.0, 45.0]);
    }

    #[test]
    fn a_rule_stays_on_the_paper_before_and_after_the_access() {
        let rule = Rule::of(day(100), day(100), day(400), &[day(90)]);

        assert_eq!(rule.span, 1, "an access of no day still draws");
        assert_eq!(rule.elapsed, 1);
        assert!((rule.now - WIDTH).abs() < f64::EPSILON);
        assert_eq!(rule.visits, [0.0]);
    }
}
