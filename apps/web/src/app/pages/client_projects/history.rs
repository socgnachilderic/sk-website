use leptos::prelude::*;

use super::deliverables::Deliverables;
use crate::features::clients::{EventKind, EventView, signed};
use crate::i18n::{Locale, td_string, use_i18n};
use crate::shared::components::Card;
use crate::shared::hydration::use_hydrated;

/// All that happened to the project, the latest first: who, when, what was
/// handed over, and what was said.
#[component]
pub(super) fn History(events: Vec<EventView>) -> impl IntoView {
    view! {
        <Card heading=|locale| td_string!(locale, client_projects.history)>
            <ol class="project-history">
                {events.into_iter().rev().map(|event| view! { <Line event /> }).collect_view()}
            </ol>
        </Card>
    }
}

fn told(locale: Locale, event: &EventView) -> String {
    let phase = event.phase.map_or("", |phase| phase.label(locale));

    match event.kind {
        EventKind::Opened => td_string!(locale, client_projects.events.opened).to_owned(),
        EventKind::Started => {
            td_string!(locale, client_projects.events.started, phase = phase).to_string()
        }
        EventKind::Submitted => {
            td_string!(locale, client_projects.events.submitted, phase = phase).to_string()
        }
        EventKind::ChangesAsked => {
            td_string!(locale, client_projects.events.changes_asked, phase = phase).to_string()
        }
        EventKind::Approved => {
            td_string!(locale, client_projects.events.approved, phase = phase).to_string()
        }
        EventKind::Stopped => td_string!(locale, client_projects.events.stopped).to_owned(),
        EventKind::Resumed => td_string!(locale, client_projects.events.resumed).to_owned(),
        EventKind::Reviewed => td_string!(locale, client_projects.events.reviewed).to_owned(),
        EventKind::Renamed if event.note.is_none() => {
            td_string!(locale, client_projects.events.retold).to_owned()
        }
        EventKind::Renamed => td_string!(locale, client_projects.events.renamed).to_owned(),
        EventKind::Document(1) => td_string!(
            locale,
            client_projects.events.document,
            name = event.note.as_deref().unwrap_or_default()
        )
        .to_string(),
        EventKind::Document(version) => td_string!(
            locale,
            client_projects.events.document_again,
            name = event.note.as_deref().unwrap_or_default(),
            version = version
        )
        .to_string(),
        EventKind::Feedback => td_string!(locale, client_projects.events.feedback).to_owned(),
        EventKind::StoryAsked => td_string!(locale, client_projects.events.story_asked).to_owned(),
        EventKind::StoryAgreed => {
            td_string!(locale, client_projects.events.story_agreed).to_owned()
        }
        EventKind::StoryDeclined => {
            td_string!(locale, client_projects.events.story_declined).to_owned()
        }
        EventKind::Messages(1) => td_string!(locale, client_projects.events.message).to_owned(),
        EventKind::Messages(count) => {
            td_string!(locale, client_projects.events.messages, count = count).to_string()
        }
    }
}

#[component]
fn Line(event: EventView) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let at = event.at;
    let by = event.client.clone();
    // A document is named by the line itself.
    let note = event
        .note
        .clone()
        .filter(|_| !matches!(event.kind, EventKind::Document(_)));
    let deliverables = event.deliverables.clone();
    let when = move || {
        let clock = at.shown(hydrated.get());
        format!(
            "{} · {}",
            clock.day.written(i18n.get_locale()),
            clock.time()
        )
    };
    view! {
        <li>
            <p class="t-sub">
                <time datetime=at.iso()>{when}</time>
                " · "
                {move || {
                    signed(by.as_deref(), i18n.get_locale())
                }}
            </p>
            <p class="t-title">{move || told(i18n.get_locale(), &event)}</p>
            {note.map(|note| view! { <p class="request-need">{note}</p> })}
            {(!deliverables.is_empty()).then(|| view! { <Deliverables deliverables /> })}
        </li>
    }
}
