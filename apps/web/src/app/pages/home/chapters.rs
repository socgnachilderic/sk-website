//! The chapters that scroll over the drawing: the greeting, then one per
//! step of the request, each with its epigraph.

use leptos::html::Section;
use leptos::prelude::*;

use super::track::CHAPTERS;
use super::typewriter::Typewriter;
use super::{Journey, JourneyQuotes};
use crate::features::availability::AvailabilityBoard;
use crate::features::quotes::Epigraph;
use crate::shared::components::ArrowIcon;
use crate::shared::i18n::{ChapterMessages, Messages, use_messages};

/// The journey step of each chapter after the greeting, as the site bounded
/// context names it.
const STEPS: [&str; CHAPTERS - 1] = [
    "interface",
    "api",
    "domain",
    "data",
    "return",
    "long-loop",
    "response",
];

/// How a chapter's text sits over the drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Placement {
    Left,
    Right,
    /// On a frosted card, for the chapters the drawing passes under.
    Card,
    /// On a card over the architect's view.
    Schema,
    Wide,
}

impl Placement {
    fn class(self) -> &'static str {
        match self {
            Self::Left => "chapter",
            Self::Right => "chapter right",
            Self::Card => "chapter card",
            Self::Schema => "chapter card on-schema",
            Self::Wide => "chapter wide",
        }
    }
}

const PLACEMENTS: [Placement; CHAPTERS] = [
    Placement::Left,
    Placement::Right,
    Placement::Card,
    Placement::Schema,
    Placement::Wide,
    Placement::Right,
    Placement::Left,
    Placement::Left,
];

#[component]
pub(super) fn Chapters(
    journey: Journey,
    quotes: JourneyQuotes,
    refs: [NodeRef<Section>; CHAPTERS],
) -> impl IntoView {
    let t = use_messages();
    let step = journey.step();

    let chapter = move |index: usize,
                        labelled_by: &'static str,
                        id: Option<fn(&Messages) -> &'static str>,
                        content: AnyView| {
        let epigraph = (index > 0).then(|| {
            let step_name = STEPS[index - 1];
            view! {
                <Suspense>
                    {move || Suspend::new(async move {
                        quotes
                            .await
                            .unwrap_or_default()
                            .into_iter()
                            .find(|quote| quote.step == step_name)
                            .map(|quote| view! { <Epigraph quote /> })
                    })}
                </Suspense>
            }
        });
        view! {
            <section
                class=PLACEMENTS[index].class()
                class:is-active=move || step.get() == index
                id=move || id.map(|id| id(t.get()))
                aria-labelledby=labelled_by
                node_ref=refs[index]
            >
                <div class="inner">
                    <div class="copy">{content} {epigraph}</div>
                </div>
            </section>
        }
    };

    view! {
        <div class="chapters">
            {chapter(0, "hello", None, greeting(journey).into_any())}
            {chapter(1, "c1", None, step_text(1, |t| &t.home.interface, None).into_any())}
            {chapter(2, "c2", None, step_text(2, |t| &t.home.api, Some(gherkin())).into_any())}
            {chapter(3, "c3", None, step_text(3, |t| &t.home.domain, Some(domain_extras())).into_any())}
            {chapter(4, "c4", Some(|t| t.anchors.work), step_text(4, |t| &t.home.data, None).into_any())}
            {chapter(5, "c5", Some(|t| t.anchors.path), step_text(5, |t| &t.home.back, Some(log())).into_any())}
            {chapter(6, "c6", Some(|t| t.anchors.method), step_text(6, |t| &t.home.long_loop, Some(method_steps())).into_any())}
            {chapter(7, "c7", None, step_text(7, |t| &t.home.response, None).into_any())}
        </div>
    }
}

/// The first screen: the pencil heading, who the owner is, and the way in.
fn greeting(journey: Journey) -> impl IntoView {
    let t = use_messages();
    let contact = move || format!("#{}", t.get().anchors.contact);
    view! {
        <Typewriter journey />
        <p class="lede">{move || t.get().home.lede}</p>
        <AvailabilityBoard />
        <div class="actions">
            <a class="btn" href=contact>
                {move || t.get().home.contact_button}
                <ArrowIcon />
            </a>
        </div>
        <span class="hint">
            <i aria-hidden="true"></i>
            {move || t.get().home.scroll_hint}
        </span>
    }
}

/// A step's layer, heading and text, then what illustrates it.
fn step_text(
    number: usize,
    messages: fn(&Messages) -> &ChapterMessages,
    extra: Option<AnyView>,
) -> impl IntoView {
    let t = use_messages();
    let id = format!("c{number}");
    view! {
        <span class="layer">{move || messages(t.get()).layer}</span>
        <h2 id=id>{move || messages(t.get()).heading}</h2>
        <p>{move || messages(t.get()).body}</p>
        {extra}
    }
}

/// The acceptance test of the API step, in Gherkin.
fn gherkin() -> AnyView {
    let t = use_messages();
    let line = move |index: usize| {
        let level = match index {
            0 => "g0",
            1 => "g1",
            _ => "g2",
        };
        let passed = (index == 4).then(|| view! { " "<span class="pass">"✓"</span> });
        view! {
            <span class=level>
                <b>{move || t.get().home.gherkin[index].0}</b>
                " "
                {move || t.get().home.gherkin[index].1}
                {passed}
            </span>
        }
    };
    view! {
        <pre class="gherkin">
            <code>{(0..5).map(line).collect_view()}</code>
        </pre>
    }
    .into_any()
}

/// The domain step's figures and practices.
fn domain_extras() -> AnyView {
    let t = use_messages();
    let figures = (0..2)
        .map(|index| {
            view! {
                <div>
                    <b>{move || t.get().home.figures[index].0}</b>
                    <span>{move || t.get().home.figures[index].1}</span>
                </div>
            }
        })
        .collect_view();
    let practices = (0..5)
        .map(|index| view! { <li class="chip">{move || t.get().home.practices[index]}</li> })
        .collect_view();
    view! {
        <div class="figures">{figures}</div>
        <ul class="chips">{practices}</ul>
    }
    .into_any()
}

/// The way back: the owner's path, read like a log.
fn log() -> AnyView {
    let t = use_messages();
    let entries = (0..5)
        .map(|index| {
            view! {
                <li>
                    <time>{move || t.get().home.log[index].0}</time>
                    {move || t.get().home.log[index].1}
                </li>
            }
        })
        .collect_view();
    view! { <ol class="log">{entries}</ol> }.into_any()
}

/// The long loop: how a product is led, from the vision to monitoring.
fn method_steps() -> AnyView {
    let t = use_messages();
    let steps = (0..9)
        .map(|index| view! { <li>{move || t.get().home.method_steps[index]}</li> })
        .collect_view();
    view! { <ol class="steps">{steps}</ol> }.into_any()
}
