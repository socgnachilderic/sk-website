//! One arrow of the diagram, inked, in progress, refused or partly drawn.

use leptos::prelude::*;

use super::script::Message;
use super::trace::Trace;
use super::{STEP, TOP};
use crate::i18n::{td_string, use_i18n};

pub(super) fn arrow(index: usize, message: Message, trace: Signal<Trace>) -> impl IntoView {
    let i18n = use_i18n();
    #[allow(
        clippy::cast_precision_loss,
        reason = "a handful of arrows, far below the precision of an f64"
    )]
    let y = TOP + index as f64 * STEP;
    let (from, to) = (message.from.x(), message.to.x());
    let direction = (to - from).signum();
    // The arrow stops short of the lifeline it points to.
    let end = to - direction * 4.0;
    let head = format!(
        "M{} {} L{end} {y} L{} {}",
        end - direction * 9.0,
        y - 5.5,
        end - direction * 9.0,
        y + 5.5
    );
    let state = move || {
        let trace = trace.get();

        if trace.refused == Some(index) {
            "message refused"
        } else if trace.current == Some(index) {
            "message current"
        } else if index < trace.inked {
            "message inked"
        } else if trace.partial.is_some_and(|(partial, _)| partial == index) {
            "message partial"
        } else {
            "message"
        }
    };
    let drawn = move || {
        trace
            .get()
            .partial
            .filter(|(partial, _)| *partial == index)
            .map(|(_, percent)| format!("--drawn: {}", f64::from(percent) / 100.0))
    };
    let refused = move || trace.get().refused == Some(index);
    let current = move || trace.get().current == Some(index);
    // While the sheet is filled in, the marble rests where the arrow is
    // drawn to, and moves on with it.
    let resting = move || {
        trace
            .get()
            .partial
            .filter(|(partial, _)| *partial == index)
            .map(|(_, percent)| f64::from(percent) / 100.0)
    };

    view! {
        <g class=state class:reply=message.reply style=drawn>
            <line x1=from y1=y x2=end y2=y pathLength="1" />
            <path class="head" d=head />
            <text x=f64::midpoint(from, to) y=y - 9.0>
                {move || {
                    let locale = i18n.get_locale();

                    if refused() {
                        td_string!(locale, sign_in.trace.refused)
                    } else {
                        (message.label)(locale)
                    }
                }}
            </text>
            <Show when=current>
                <circle
                    class="marble"
                    cx=from
                    cy=y
                    r="5.5"
                    style=format!("--run: {}px", end - from)
                />
            </Show>
            <Show when=move || resting().is_some()>
                <circle
                    class="marble resting"
                    cx=from
                    cy=y
                    r="5.5"
                    style=move || {
                        format!("transform: translateX({}px)", (end - from) * resting().unwrap_or_default())
                    }
                />
            </Show>
        </g>
    }
}
