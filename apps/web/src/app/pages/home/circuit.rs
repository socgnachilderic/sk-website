//! The drawing beside the journey: a circuit of modules (interface, API,
//! domain, data) on a rail, the marble that runs it, the owner's figure and
//! the drafting tools of each step. Decorative: screen readers skip it.

use std::f64::consts::{FRAC_PI_2, TAU};

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;

use super::Journey;
use super::track::{TICKS, TICKS_X};
use super::typewriter::screen_lines;
use crate::i18n::{Locale, scope_locale, t_string, td_string, use_i18n};
use crate::shared::browser;

/// The rail, in drawing units (`viewBox="0 0 600 780"`).
pub(super) const RAIL: &str = "M200 214 C200 262 172 282 172 330 C172 362 300 352 420 352 C470 352 420 470 300 486 C228 496 230 560 240 640 C246 690 420 712 520 700 C540 698 540 680 540 640 L540 150 C540 112 470 104 342 118";

/// The years of the way back, matching [`TICKS`] from the bottom up.
const YEARS: [&str; 4] = ["2021", "2022", "2025", "2026"];

/// Colours of the event-storming notes: orange events, red commands, white
/// rules, blue queries, yellow actors.
const NOTE_COLOURS: [&str; 9] = [
    "#FFB866", "#D7261E", "#FFFFFF", "#FFB866", "#9BD4F5", "#FFE27A", "#FFB866", "#FFFFFF",
    "#9BD4F5",
];

/// Where each note folds into the circuit.
const NOTE_TARGETS: [(f64, f64); 9] = [
    (194.0, 130.0),
    (150.0, 321.0),
    (437.0, 340.0),
    (234.0, 490.0),
    (234.0, 490.0),
    (243.0, 669.0),
    (243.0, 669.0),
    (540.0, 400.0),
    (194.0, 130.0),
];

#[allow(
    clippy::too_many_lines,
    reason = "one drawing, read from top to bottom like the picture it makes"
)]
#[component]
pub(super) fn Circuit(journey: Journey) -> impl IntoView {
    let i18n = use_i18n();
    let lines = Memo::new(move |_| {
        let (phrase, shown) = journey.typed.get();
        journey
            .phrases
            .with(|phrases| screen_lines(phrases.get(phrase).map_or("", String::as_str), shown))
    });

    view! {
        <svg viewBox="0 0 600 780">
            <ProductLoop />

            <path class="rail-line" d=RAIL />
            <path
                class="rail-done"
                d=RAIL
                style:stroke-dasharray=move || {
                    format!("{:.1} {:.1}", journey.length.get(), journey.total.get().max(1.0))
                }
                style:opacity=move || { if journey.total.get() > 0.0 { "" } else { "0" } }
            />
            <path class="read-path" d="M412 512 C470 540 420 600 350 640" />

            <g class="module" style="--delay: .1s">
                <rect class="side" x="66" y="54" width="268" height="172" rx="18" />
                <rect class="m" x="60" y="44" width="268" height="172" rx="18" />
                <path class="m" d="M60 76h268" fill="none" />
                <circle class="ink-2" cx="82" cy="60" r="5" />
                <circle class="ink-2" cx="98" cy="60" r="5" />
                <circle class="ink-2" cx="114" cy="60" r="5" />
                <rect class="soft" x="138" y="53" width="168" height="14" rx="7" />
                <g class="hello">
                    <text class="screen-text" x="84" y="122">{move || lines.get().0}</text>
                    <text class="screen-text" x="84" y="148">{move || lines.get().1}</text>
                    <rect class="accent-fill" x="84" y="166" width="96" height="24" rx="12" />
                </g>
                <g class="ok">
                    <text class="screen-text code" x="84" y="122">"200 OK"</text>
                    <text class="screen-text" x="84" y="150">{move || t_string!(i18n, home.drawing.answered)}</text>
                    <rect class="accent-fill" x="84" y="166" width="120" height="24" rx="12" />
                </g>
            </g>

            // The character stands here (see `character`): its shadow is drawn.
            <ellipse class="shadow" cx="392" cy="221" rx="40" ry="8" />

            <g class="module" style="--delay: .25s">
                <rect class="side" x="56" y="270" width="200" height="118" rx="16" />
                <rect class="m" x="50" y="262" width="200" height="118" rx="16" />
                <text class="lbl" x="66" y="284">{move || t_string!(i18n, home.drawing.interface)}</text>
                <rect class="block b1 soft outl" x="66" y="296" width="56" height="26" rx="13" />
                <rect class="block b2 soft outl" x="130" y="296" width="100" height="26" rx="8" />
                <rect class="block b3 soft outl" x="66" y="330" width="164" height="36" rx="8" />
            </g>

            <g class="module" style="--delay: .4s">
                <rect class="side" x="406" y="300" width="20" height="96" rx="6" />
                <rect class="side" x="456" y="300" width="20" height="96" rx="6" />
                <rect class="m" x="402" y="292" width="20" height="96" rx="6" />
                <rect class="m" x="452" y="292" width="20" height="96" rx="6" />
                <rect class="m" x="394" y="280" width="86" height="18" rx="6" />
                <text class="lbl" x="404" y="270">{move || t_string!(i18n, home.drawing.api)}</text>
                <g class="check">
                    <circle class="ok-fill" cx="437" cy="250" r="13" />
                    <path
                        d="m430 250 5 5 9-10"
                        fill="none"
                        stroke="#FFFFFF"
                        stroke-width="3"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                    />
                </g>
                <rect class="cube ink-2" x="372" y="340" width="20" height="20" rx="4" />
                <g class="err">
                    <rect class="accent-fill" x="330" y="296" width="44" height="24" rx="6" />
                    <text class="err-code" x="339" y="313">"400"</text>
                </g>
            </g>

            <g class="module" style="--delay: .55s">
                <rect class="side" x="62" y="438" width="356" height="120" rx="18" />
                <rect class="m" x="56" y="430" width="356" height="120" rx="18" />
                <text class="lbl" x="72" y="452">{move || t_string!(i18n, home.drawing.domain)}</text>
                <rect class="soft dash" x="72" y="462" width="98" height="74" rx="10" />
                <rect class="soft dash" x="184" y="462" width="98" height="74" rx="10" />
                <rect class="soft dash" x="296" y="462" width="100" height="74" rx="10" />
                <g class="ctx">
                    <text class="lbl" x="82" y="528">{move || t_string!(i18n, home.drawing.contexts.identity)}</text>
                    <text class="lbl" x="194" y="528">{move || t_string!(i18n, home.drawing.contexts.resume)}</text>
                    <text class="lbl" x="306" y="528">{move || t_string!(i18n, home.drawing.contexts.projects)}</text>
                </g>
                <g class="event">
                    <rect x="190" y="470" width="86" height="34" rx="4" fill="#FFB866" />
                    <text class="event-text" x="198" y="485">{move || t_string!(i18n, home.drawing.event.subject)}</text>
                    <text class="event-text" x="198" y="498">{move || t_string!(i18n, home.drawing.event.verb)}</text>
                </g>
            </g>

            <g class="module" style="--delay: .7s">
                <rect class="side" x="144" y="602" width="210" height="150" rx="16" />
                <rect class="m" x="138" y="594" width="210" height="150" rx="16" />
                <text class="lbl" x="152" y="616">{move || t_string!(i18n, home.drawing.data)}</text>
                <g class="drawer drawer-1">
                    <rect class="m" x="152" y="626" width="182" height="32" rx="8" />
                    <rect class="ink" x="230" y="639" width="26" height="6" rx="3" />
                </g>
                <g class="drawer">
                    <rect class="m" x="152" y="664" width="182" height="32" rx="8" />
                    <rect class="ink" x="230" y="677" width="26" height="6" rx="3" />
                </g>
                <g class="drawer">
                    <rect class="m" x="152" y="702" width="182" height="32" rx="8" />
                    <rect class="ink" x="230" y="715" width="26" height="6" rx="3" />
                </g>
                <rect class="m" x="14" y="612" width="92" height="52" rx="10" />
                <text class="lbl" x="28" y="643">{move || t_string!(i18n, home.drawing.facts)}</text>
                <path class="m belt" d="M136 716H44v-48" fill="none" />
                <g>
                    <rect class="belt-item ink-2" x="112" y="709" width="14" height="14" rx="3" />
                    <rect class="belt-item ink-2" x="112" y="709" width="14" height="14" rx="3" />
                    <rect class="belt-item ink-2" x="112" y="709" width="14" height="14" rx="3" />
                </g>
            </g>

            <g class="trace" transform="translate(424 566)">
                <rect class="m" x="0" y="0" width="92" height="84" rx="10" />
                <text class="lbl" x="10" y="18">{move || t_string!(i18n, home.drawing.trace)}</text>
                <rect class="bar" x="10" y="28" width="62" height="7" rx="3" />
                <rect class="bar" x="24" y="40" width="20" height="7" rx="3" />
                <rect class="bar" x="34" y="52" width="34" height="7" rx="3" />
                <rect class="bar" x="50" y="64" width="22" height="7" rx="3" />
            </g>

            <g class="module" style="--delay: .85s">
                {TICKS
                    .into_iter()
                    .enumerate()
                    .map(|(index, y)| {
                        view! {
                            <circle
                                class="tick"
                                class:on=move || { journey.ticks.get() > index }
                                cx=TICKS_X
                                cy=y
                                r="7"
                            />
                        }
                    })
                    .collect_view()}
                {TICKS
                    .into_iter()
                    .enumerate()
                    .map(|(index, y)| {
                        let year = move || YEARS.get(index).copied().unwrap_or(t_string!(i18n, home.drawing.next));
                        view! { <text class="lbl" x="562" y=y + 4.0>{year}</text> }
                    })
                    .collect_view()}
            </g>

            <DraftingTools />

            <g class="marble-group" transform=move || {
                let (x, y) = journey.marble.get();
                format!("translate({x:.1} {y:.1})")
            }>
                <ellipse class="shadow" cx="0" cy="13" rx="11" ry="4" />
                <circle class="marble" r="12" />
                <circle class="marble-hi" cx="-4" cy="-4" r="3.5" />
                <g class="persona">
                    <rect x="16" y="-30" width="76" height="20" rx="10" />
                    <text x="26" y="-16">{move || t_string!(i18n, home.drawing.persona)}</text>
                </g>
            </g>

            <Notes />
        </svg>
    }
}

/// One drafting tool per step: dimension lines on the interface, a set
/// square on the API, a compass on the domain, a magnifier on the data.
#[component]
fn DraftingTools() -> impl IntoView {
    view! {
        <g class="tool t1">
            <path class="cote" d="M50 240h200M50 233v14M250 233v14M50 240l9-4v8ZM250 240l-9-4v8Z" />
            <text class="cote-t" x="150" y="232" text-anchor="middle">"200"</text>
            <path class="cote" d="M34 262v118M27 262h14M27 380h14" />
            <text class="cote-t" x="22" y="325" text-anchor="middle" transform="rotate(-90 22 325)">
                "118"
            </text>
        </g>
        <g class="tool t2">
            <path class="m" d="M478 282v-64l46 64Z" stroke-linejoin="round" />
            <path class="m" d="M487 272v-30l21 30Z" stroke-linejoin="round" />
            <path class="square-corner" d="M478 272h10v10" />
            <path class="tick-s" d="M478 228h6M478 238h4M478 248h6M478 258h4" />
        </g>
        <g class="tool t3">
            <path class="arc" d="M300 498 A120 120 0 0 1 120 498" pathLength="1" />
            <g class="compass">
                <circle class="m" cx="210" cy="372" r="9" />
                <path class="m compass-leg" d="M206 380 176 494M214 380l30 112" />
                <path class="compass-point" d="m176 494-3 10" />
                <path class="lead" d="m244 492 4 10" />
            </g>
        </g>
        <g class="tool loupe">
            <path class="handle" d="M291 693 318 720" />
            <circle class="lens" cx="270" cy="672" r="30" />
            <circle class="lens-ring" cx="270" cy="672" r="30" />
            <path class="glint" d="M252 660a20 20 0 0 1 14-10" />
        </g>
    }
}

const LOOP_STAGES: usize = 9;

/// The stages of the product's long loop, around the circuit.
fn product_loop(locale: Locale) -> [&'static str; LOOP_STAGES] {
    let locale = scope_locale!(locale, home.drawing.product_loop);
    [
        td_string!(locale, vision),
        td_string!(locale, impact),
        td_string!(locale, personas),
        td_string!(locale, event_storming),
        td_string!(locale, story_map),
        td_string!(locale, example_map),
        td_string!(locale, tests),
        td_string!(locale, delivery),
        td_string!(locale, monitoring),
    ]
}

/// The words of the event-storming notes, in the order they fold.
fn notes(locale: Locale) -> [&'static str; NOTE_COLOURS.len()] {
    let locale = scope_locale!(locale, home.drawing.notes);
    [
        td_string!(locale, need),
        td_string!(locale, command),
        td_string!(locale, rule),
        td_string!(locale, event),
        td_string!(locale, query),
        td_string!(locale, actor),
        td_string!(locale, outcome),
        td_string!(locale, view),
        td_string!(locale, policy),
    ]
}

/// The product's long loop, drawn around the circuit for the method step.
#[component]
fn ProductLoop() -> impl IntoView {
    let i18n = use_i18n();
    let count = LOOP_STAGES;
    let nodes = (0..count)
        .map(|index| {
            #[allow(clippy::cast_precision_loss, reason = "nine stages")]
            let angle = -FRAC_PI_2 + index as f64 / count as f64 * TAU;
            let (x, y) = (300.0 + 420.0 * angle.cos(), 400.0 + 490.0 * angle.sin());
            // Labels on the left half read towards the circuit.
            let right = angle.cos() >= -0.05;
            let label = move || product_loop(i18n.get_locale())[index];
            view! {
                <g class="loop-node">
                    <circle cx=format!("{x:.1}") cy=format!("{y:.1}") r="14" />
                    <text
                        x=format!("{:.1}", if right { x + 26.0 } else { x - 26.0 })
                        y=format!("{:.1}", y + 8.0)
                        text-anchor=if right { "start" } else { "end" }
                    >
                        {label}
                    </text>
                </g>
            }
        })
        .collect_view();

    view! {
        <g class="loop">
            <ellipse class="loop-ring" cx="300" cy="400" rx="420" ry="490" />
            {nodes}
        </g>
    }
}

/// The event-storming notes that fold into the circuit on the first visit of
/// a session. The stylesheet plays them only under `html.prologue`; the
/// prologue ends when the last note has folded.
#[component]
fn Notes() -> impl IntoView {
    let i18n = use_i18n();
    let notes = (0..NOTE_COLOURS.len())
        .map(|index| {
            let (column, row) = (index % 3, index / 3);
            #[allow(clippy::cast_precision_loss, reason = "nine notes")]
            let (x, y) = (110.0 + column as f64 * 140.0, 250.0 + row as f64 * 110.0);
            #[allow(
                clippy::cast_possible_wrap,
                clippy::cast_possible_truncation,
                reason = "nine notes"
            )]
            let tilt = (index * 37 % 9) as i32 - 4;
            let (target_x, target_y) = NOTE_TARGETS[index];
            let style = format!(
                "--dx: {:.0}px; --dy: {:.0}px; --tilt: {tilt}deg; --r: {}deg; --i: {index}",
                target_x - (x + 50.0),
                target_y - (y + 40.0),
                tilt * 4,
            );
            let colour = NOTE_COLOURS[index];
            let last = index + 1 == NOTE_COLOURS.len();
            let word = move || notes(i18n.get_locale())[index];
            view! {
                <g class="storm-note" class:last=last style=style>
                    <rect x=x y=y width="100" height="80" rx="4" fill=colour />
                    <text x=x + 10.0 y=y + 24.0 class:on-red=colour == "#D7261E">
                        {word}
                    </text>
                </g>
            }
        })
        .collect_view();

    view! {
        <g
            class="notes"
            on:animationend=|event| {
                let last_folded = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                    .is_some_and(|note| note.class_list().contains("last"));

                if last_folded {
                    browser::set_root_class("prologue", false);
                }
            }
        >
            {notes}
        </g>
    }
}
