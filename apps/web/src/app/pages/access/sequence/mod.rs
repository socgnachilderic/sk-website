//! Signing in, or setting the site up, drawn as a sequence diagram on
//! tracing paper: who talks to whom for the method chosen, inked as the sign-in goes, with the vermilion
//! marble carrying the request on the step in progress. It only illustrates:
//! the form says everything in words.

mod arrow;
mod script;
mod trace;

use leptos::prelude::*;

use crate::i18n::{td_string, use_i18n};
use arrow::arrow;
use script::Lane;
pub(super) use script::Script;
pub(super) use trace::Trace;

const TOP: f64 = 112.0;
const STEP: f64 = 54.0;

/// The diagram, on the tracing paper beside the form.
#[component]
pub(super) fn Sequence(script: Signal<Script>, trace: Signal<Trace>) -> impl IntoView {
    let i18n = use_i18n();

    let drawing = move || {
        let script = script.get();
        let messages = script.messages();
        #[allow(
            clippy::cast_precision_loss,
            reason = "a handful of arrows, far below the precision of an f64"
        )]
        let height = TOP + messages.len() as f64 * STEP + 24.0;
        let heads = [
            (Lane::You, td_string!(i18n.get_locale(), sign_in.trace.you)),
            (Lane::Site, "skc"),
            (Lane::Third, script.third(i18n.get_locale())),
        ]
        .map(|(lane, name)| {
            let x = lane.x();
            view! {
                <g class="actor">
                    <rect x=x - 46.0 y="24" width="92" height="34" rx="9" />
                    <text x=x y="45.5">{name}</text>
                    <line class="lifeline" x1=x y1="58" x2=x y2=height - 12.0 />
                </g>
            }
        });
        let arrows = messages
            .iter()
            .enumerate()
            .map(|(index, message)| arrow(index, *message, trace))
            .collect_view();
        view! {
            <svg viewBox=format!("0 0 360 {height}") role="presentation">
                {heads}
                {arrows}
            </svg>
        }
    };

    view! {
        <figure class="sequence" aria-hidden="true">
            {drawing}
            <figcaption>{move || script.get().caption(i18n.get_locale())}</figcaption>
        </figure>
    }
}
