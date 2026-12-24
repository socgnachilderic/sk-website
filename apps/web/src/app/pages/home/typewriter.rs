//! The heading written by a pencil and rubbed out by an eraser, phrase after
//! phrase. The circuit's screen shows the same text as it is written.
//!
//! Every phrase is laid out up front in one grid cell, so the heading keeps
//! the height of the longest one and nothing below it moves. The page is
//! rendered with the first phrase written: it is what screen readers, visitors
//! without JavaScript and those who reduce motion read.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use leptos::html::{H1, Span};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::Journey;
use crate::shared::browser::{self, bounds};

/// Delay before the pencil starts, in milliseconds.
const FIRST_DELAY: u32 = 650;
/// How long a phrase stays written: longer for the greeting.
const GREETING_PAUSE: u32 = 3600;
const PHRASE_PAUSE: u32 = 2400;
/// Where the screen's first line is cut: the phrase fits on one line up to
/// this many characters.
const SCREEN_LINE: usize = 18;

/// The two lines of the circuit's screen when `shown` characters of `phrase`
/// are written. The cut is chosen on the whole phrase, so words never jump
/// from one line to the other while it is written.
pub(super) fn screen_lines(phrase: &str, shown: usize) -> (String, String) {
    let characters: Vec<char> = phrase.chars().collect();

    // The second line starts after the space the phrase is cut at, if any.
    let (cut, skip) = if characters.len() > SCREEN_LINE {
        characters[..SCREEN_LINE - 1]
            .iter()
            .rposition(|&c| c == ' ')
            .map_or((SCREEN_LINE - 1, 0), |space| (space, 1))
    } else {
        (characters.len(), 0)
    };

    let shown = shown.min(characters.len());
    let first = characters[..shown.min(cut)].iter().collect();
    let second = characters
        .get(cut + skip..shown)
        .map(|rest| rest.iter().collect())
        .unwrap_or_default();
    (first, second)
}

/// How long the pencil pauses after writing `character`, in milliseconds.
fn pause_after(character: char) -> u32 {
    match character {
        ',' => 280,
        ' ' | '\u{a0}' => 70,
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a random delay between 38 and 78 ms"
        )]
        _ => 38 + (browser::random() * 40.0) as u32,
    }
}

/// The pencil or the eraser, moved over the heading by the writing loop.
#[derive(Debug, Clone, Copy)]
struct Hand {
    node: NodeRef<Span>,
    shown: RwSignal<bool>,
    at: RwSignal<String>,
    /// Where its tip sits on a character, as a share of its own size.
    offset: (f64, f64),
}

impl Hand {
    fn new(offset: (f64, f64)) -> Self {
        Self {
            node: NodeRef::new(),
            shown: RwSignal::new(false),
            at: RwSignal::new(String::new()),
            offset,
        }
    }

    /// Puts the hand on the `index`-th character of `phrase`.
    fn place(self, heading: NodeRef<H1>, phrase: usize, index: usize) {
        let (Some(heading), Some(node)) = (heading.get_untracked(), self.node.get_untracked())
        else {
            return;
        };

        // The first child of a phrase is the caret before its first letter.
        let selector = format!(
            ".ph:nth-child({}) > span:nth-child({})",
            phrase + 1,
            index + 2
        );

        let Ok(Some(character)) = heading.query_selector(&selector) else {
            return;
        };

        let (left, top, ..) = bounds(&heading);
        let (c_left, c_top, c_width, c_height) = bounds(&character);
        let size = bounds(&node).2;
        self.at.set(format!(
            "translate({:.1}px, {:.1}px)",
            c_left + c_width - left + self.offset.0 * size,
            c_top + c_height - top - size + self.offset.1 * size,
        ));
    }
}

#[component]
pub(super) fn Typewriter(journey: Journey) -> impl IntoView {
    let heading = NodeRef::<H1>::new();
    let pen = Hand::new((-0.08, 0.04));
    let eraser = Hand::new((-0.55, 0.1));
    let busy = RwSignal::new(false);
    let pen_lifted = RwSignal::new(false);

    let alive = Arc::new(AtomicBool::new(true));
    on_cleanup({
        let alive = alive.clone();
        move || alive.store(false, Ordering::Relaxed)
    });

    Effect::new(move |_| {
        if browser::reduced_motion() {
            return;
        }

        let alive = alive.clone();
        spawn_local(async move {
            let running = || alive.load(Ordering::Relaxed);
            browser::sleep(FIRST_DELAY).await;
            let mut phrase = 0;

            while running() {
                let text: Vec<char> = journey
                    .phrases
                    .with_untracked(|phrases| phrases.get(phrase).cloned().unwrap_or_default())
                    .chars()
                    .collect();

                // Write.
                journey.typed.set((phrase, 0));
                busy.set(true);
                pen_lifted.set(false);
                pen.shown.set(true);

                for (index, &character) in text.iter().enumerate() {
                    if !running() {
                        return;
                    }

                    journey.typed.set((phrase, index + 1));
                    pen.place(heading, phrase, index);
                    browser::sleep(pause_after(character)).await;
                }

                pen_lifted.set(true);
                busy.set(false);
                browser::sleep(500).await;
                pen.shown.set(false);
                browser::sleep(if phrase == 0 {
                    GREETING_PAUSE
                } else {
                    PHRASE_PAUSE
                })
                .await;

                // Rub out.
                busy.set(true);
                eraser.shown.set(true);

                for index in (0..text.len()).rev() {
                    if !running() {
                        return;
                    }

                    eraser.place(heading, phrase, index);
                    journey.typed.set((phrase, index));
                    browser::sleep(22).await;
                }

                eraser.shown.set(false);
                browser::sleep(260).await;
                phrase = (phrase + 1) % journey.phrases.with_untracked(Vec::len).max(1);
            }
        });
    });

    view! {
        <h1 id="hello" class="typed" node_ref=heading>
            <span class="sr-only">
                {move || journey.phrases.with(|phrases| phrases.first().cloned())}
            </span>
            <span class="type" class:busy=busy aria-hidden="true">
                <Phrases journey />
            </span>
            <span
                class="tool-hand pen"
                class:show=pen.shown
                class:lift=pen_lifted
                style:transform=pen.at
                node_ref=pen.node
                aria-hidden="true"
            >
                <PencilDrawing />
            </span>
            <span
                class="tool-hand eraser"
                class:show=eraser.shown
                style:transform=eraser.at
                node_ref=eraser.node
                aria-hidden="true"
            >
                <EraserDrawing />
            </span>
        </h1>
    }
}

#[component]
fn PencilDrawing() -> impl IntoView {
    view! {
        <svg viewBox="0 0 40 40">
            <path class="pen-body" d="M3 37 7 26 30 3l7 7-23 23Z" />
            <path class="pen-groove" d="m24 9 7 7" />
            <path
                class="pen-cap"
                d="m30 3 7 7 1.6-1.6a3.2 3.2 0 0 0 0-4.5l-2.5-2.5a3.2 3.2 0 0 0-4.5 0Z"
            />
            <path class="pen-wood" d="M3 37 7 26l7 7Z" />
            <path class="pen-body" d="M3 37l1.6-4.4 2.8 2.8Z" />
        </svg>
    }
}

#[component]
fn EraserDrawing() -> impl IntoView {
    view! {
        <svg viewBox="0 0 40 40">
            <g transform="rotate(-24 20 24)">
                <rect class="eraser-sleeve" x="4" y="16" width="32" height="18" rx="4" />
                <path class="eraser-rubber" d="M18 16h14a4 4 0 0 1 4 4v10a4 4 0 0 1-4 4H18Z" />
            </g>
        </svg>
    }
}

/// Every phrase, one letter per element, stacked in one grid cell: the
/// stylesheet shows the letters written so far.
#[component]
fn Phrases(journey: Journey) -> impl IntoView {
    move || {
        journey
            .phrases
            .get()
            .into_iter()
            .enumerate()
            .map(|(phrase, text)| {
                let characters = text
                    .chars()
                    .enumerate()
                    .map(|(index, character)| {
                        view! {
                            <span
                                class:on=move || {
                                    let (current, shown) = journey.typed.get();
                                    current == phrase && index < shown
                                }
                                class:at=move || journey.typed.get() == (phrase, index + 1)
                            >
                                {character.to_string()}
                            </span>
                        }
                    })
                    .collect_view();
                view! {
                    <span class="ph" class:live=move || journey.typed.get().0 == phrase>
                        <span class="on" class:at=move || journey.typed.get() == (phrase, 0)>
                            "\u{200b}"
                        </span>
                        {characters}
                    </span>
                }
            })
            .collect_view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_phrase_fits_on_one_line() {
        assert_eq!(
            screen_lines("Hello, I'm Ada.", 15),
            ("Hello, I'm Ada.".into(), String::new())
        );
    }

    #[test]
    fn a_long_phrase_is_cut_at_a_space_before_the_limit() {
        let phrase = "Bonjour, je\u{a0}suis Childéric.";
        assert_eq!(
            screen_lines(phrase, 100),
            ("Bonjour, je\u{a0}suis".into(), "Childéric.".into())
        );
        assert_eq!(screen_lines(phrase, 4), ("Bonj".into(), String::new()));
        assert_eq!(
            screen_lines(phrase, 20),
            ("Bonjour, je\u{a0}suis".into(), "Chi".into())
        );
    }

    #[test]
    fn a_phrase_without_space_is_cut_at_the_limit() {
        let phrase = "abcdefghijklmnopqrstuvwxyz";
        assert_eq!(
            screen_lines(phrase, 26),
            ("abcdefghijklmnopq".into(), "rstuvwxyz".into())
        );
    }

    #[test]
    fn the_pencil_pauses_longer_after_a_comma() {
        assert_eq!(pause_after(','), 280);
        assert_eq!(pause_after(' '), 70);
    }
}
