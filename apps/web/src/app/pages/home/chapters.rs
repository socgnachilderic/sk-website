//! The chapters that scroll over the drawing: the greeting, then one per
//! step of the request, each with its epigraph.

use leptos::html::Section;
use leptos::prelude::*;

use super::project_rail::ProjectRail;
use super::track::CHAPTERS;
use super::typewriter::Typewriter;
use super::{Journey, JourneyQuotes};
use crate::app::routes::{HomeSection, Page};
use crate::features::availability::AvailabilityHeadline;
use crate::features::quotes::Epigraph;
use crate::i18n::{Locale, scope_locale, t_string, td_string, use_i18n};
use crate::shared::components::ArrowIcon;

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
    let step = journey.step();

    // A chapter's text, its epigraph, then where it leads, if anywhere.
    let chapter = move |index: usize,
                        labelled_by: &'static str,
                        id: Option<HomeSection>,
                        content: AnyView,
                        further: Option<AnyView>| {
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
                id=id.map(HomeSection::anchor)
                aria-labelledby=labelled_by
                node_ref=refs[index]
            >
                <div class="inner">
                    <div class="copy">{content} {epigraph} {further}</div>
                </div>
            </section>
        }
    };

    view! {
        <div class="chapters">
            {chapter(0, "hello", None, greeting(journey).into_any(), None)}
            {chapter(1, "c1", None, step_text(1, lines!(interface), Some(interface_sketch())).into_any(), None)}
            {chapter(2, "c2", None, step_text(2, lines!(api), Some(gherkin())).into_any(), None)}
            {chapter(3, "c3", None, step_text(3, lines!(domain), Some(domain_extras())).into_any(), None)}
            {chapter(
                4,
                "c4",
                Some(HomeSection::Work),
                step_text(4, lines!(data), Some(view! { <ProjectRail /> }.into_any())).into_any(),
                None,
            )}
            {chapter(
                5,
                "c5",
                Some(HomeSection::Path),
                step_text(5, lines!(back), Some(log())).into_any(),
                Some(further(Page::Resume, |locale| td_string!(locale, home.back.further))),
            )}
            {chapter(
                6,
                "c6",
                Some(HomeSection::Method),
                step_text(6, lines!(long_loop), Some(method_steps())).into_any(),
                Some(further(Page::Method, |locale| td_string!(locale, home.long_loop.further))),
            )}
            {chapter(7, "c7", None, step_text(7, lines!(response), None).into_any(), None)}
        </div>
    }
}

/// The first screen: the pencil heading, who the owner is, and the way in.
fn greeting(journey: Journey) -> impl IntoView {
    let i18n = use_i18n();
    let projects = format!("#{}", HomeSection::Work.anchor());
    let contact = format!("#{}", HomeSection::Contact.anchor());
    view! {
        <Typewriter journey />
        <p class="lede">{move || t_string!(i18n, home.lede)}</p>
        <AvailabilityHeadline />
        <div class="actions">
            <a class="btn" href=projects>
                {move || t_string!(i18n, home.projects_button)}
                <ArrowIcon />
            </a>
            <a class="more-link" href=contact>
                {move || t_string!(i18n, home.contact_button)}
            </a>
        </div>
        <span class="hint">
            <i aria-hidden="true"></i>
            {move || t_string!(i18n, home.scroll_hint)}
        </span>
    }
}

/// The link that closes a chapter, to the page that tells the rest.
fn further(page: Page, label: fn(Locale) -> &'static str) -> AnyView {
    let i18n = use_i18n();
    view! {
        <a class="more-link" href=move || page.path(i18n.get_locale())>
            {move || label(i18n.get_locale())}
            <ArrowIcon />
        </a>
    }
    .into_any()
}

/// A step chapter's layer, heading and text, in a language.
type Lines = fn(Locale) -> [&'static str; 3];

/// The [`Lines`] of the chapter keyed `home.$chapter` in the locale files.
macro_rules! lines {
    ($chapter:ident) => {
        |locale: Locale| {
            let locale = scope_locale!(locale, home.$chapter);
            [
                td_string!(locale, layer),
                td_string!(locale, heading),
                td_string!(locale, body),
            ]
        }
    };
}
use lines;

/// A step's layer, heading and text, then what illustrates it.
fn step_text(number: usize, lines: Lines, extra: Option<AnyView>) -> impl IntoView {
    let i18n = use_i18n();
    let id = format!("c{number}");
    let line = move |index: usize| move || lines(i18n.get_locale())[index];
    view! {
        <span class="layer">{line(0)}</span>
        <h2 id=id>{line(1)}</h2>
        <p>{line(2)}</p>
        {extra}
    }
}

/// The interface step's illustration: a screen drawn as its wireframe, the
/// way an interface starts. Decorative: the text says what it shows.
fn interface_sketch() -> AnyView {
    view! {
        <div class="interface-sketch" aria-hidden="true">
            <svg viewBox="0 0 640 360">
                <rect class="screen" x="40" y="36" width="560" height="288" rx="14" />
                <rect class="ink" x="64" y="64" width="150" height="14" rx="7" />
                <rect class="ink" x="64" y="100" width="300" height="26" rx="8" />
                <rect class="ink" x="64" y="146" width="240" height="12" rx="6" />
                <rect class="ink" x="64" y="166" width="200" height="12" rx="6" />
                <rect class="action" x="64" y="206" width="120" height="34" rx="17" />
                <rect class="picture" x="392" y="96" width="180" height="200" rx="12" />
            </svg>
        </div>
    }
    .into_any()
}

/// The acceptance test of the API step, keyword then text, line by line.
fn gherkin_lines(locale: Locale) -> [(&'static str, &'static str); 5] {
    let locale = scope_locale!(locale, home.gherkin);
    [
        (
            td_string!(locale, feature.keyword),
            td_string!(locale, feature.text),
        ),
        (
            td_string!(locale, scenario.keyword),
            td_string!(locale, scenario.text),
        ),
        (
            td_string!(locale, given.keyword),
            td_string!(locale, given.text),
        ),
        (
            td_string!(locale, when.keyword),
            td_string!(locale, when.text),
        ),
        (
            td_string!(locale, then.keyword),
            td_string!(locale, then.text),
        ),
    ]
}

/// The acceptance test of the API step, in Gherkin.
fn gherkin() -> AnyView {
    let i18n = use_i18n();
    let line = move |index: usize| {
        let level = match index {
            0 => "g0",
            1 => "g1",
            _ => "g2",
        };

        let passed = (index == 4).then(|| view! { " "<span class="pass">"✓"</span> });
        let words = move || gherkin_lines(i18n.get_locale())[index];
        view! {
            <span class=level>
                <b>{move || words().0}</b>
                " "
                {move || words().1}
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

/// The domain step's figures, value then label.
fn figures(locale: Locale) -> [(&'static str, &'static str); 2] {
    let locale = scope_locale!(locale, home.figures);
    [
        (
            td_string!(locale, years.value),
            td_string!(locale, years.label),
        ),
        (
            td_string!(locale, team.value),
            td_string!(locale, team.label),
        ),
    ]
}

/// The practices of the domain step.
fn practices(locale: Locale) -> [&'static str; 5] {
    let locale = scope_locale!(locale, home.practices);
    [
        td_string!(locale, event_storming),
        td_string!(locale, ddd),
        td_string!(locale, cqrs),
        td_string!(locale, hexagonal),
        td_string!(locale, tdd),
    ]
}

/// The domain step's figures and practices.
fn domain_extras() -> AnyView {
    let i18n = use_i18n();
    let figures = (0..2)
        .map(|index| {
            let figure = move || figures(i18n.get_locale())[index];
            view! {
                <div>
                    <b>{move || figure().0}</b>
                    <span>{move || figure().1}</span>
                </div>
            }
        })
        .collect_view();
    let practices = (0..5)
        .map(|index| view! { <li class="chip">{move || practices(i18n.get_locale())[index]}</li> })
        .collect_view();
    view! {
        <div class="figures">{figures}</div>
        <ul class="chips">{practices}</ul>
    }
    .into_any()
}

/// The owner's path, years then role.
fn log_entries(locale: Locale) -> [(&'static str, &'static str); 5] {
    let locale = scope_locale!(locale, home.log);
    [
        (
            td_string!(locale, degree.years),
            td_string!(locale, degree.role),
        ),
        (
            td_string!(locale, frontend.years),
            td_string!(locale, frontend.role),
        ),
        (
            td_string!(locale, lead.years),
            td_string!(locale, lead.role),
        ),
        (
            td_string!(locale, full_stack.years),
            td_string!(locale, full_stack.role),
        ),
        (
            td_string!(locale, consultant.years),
            td_string!(locale, consultant.role),
        ),
    ]
}

/// The way back: the owner's path, read like a log.
fn log() -> AnyView {
    let i18n = use_i18n();
    let entries = (0..5)
        .map(|index| {
            let entry = move || log_entries(i18n.get_locale())[index];
            view! {
                <li>
                    <time>{move || entry().0}</time>
                    {move || entry().1}
                </li>
            }
        })
        .collect_view();
    view! { <ol class="log">{entries}</ol> }.into_any()
}

/// How a product is led, from the vision to monitoring.
fn method(locale: Locale) -> [&'static str; 9] {
    let locale = scope_locale!(locale, home.method_steps);
    [
        td_string!(locale, vision),
        td_string!(locale, impact_mapping),
        td_string!(locale, personas),
        td_string!(locale, event_storming),
        td_string!(locale, story_mapping),
        td_string!(locale, example_mapping),
        td_string!(locale, tests),
        td_string!(locale, delivery),
        td_string!(locale, monitoring),
    ]
}

/// The long loop: how a product is led, from the vision to monitoring.
fn method_steps() -> AnyView {
    let i18n = use_i18n();
    let steps = (0..9)
        .map(|index| view! { <li>{move || method(i18n.get_locale())[index]}</li> })
        .collect_view();
    view! { <ol class="steps">{steps}</ol> }.into_any()
}
