use leptos::prelude::*;
use leptos_icons::Icon;

use super::todo::{quoted, short};
use crate::app::routes::Page;
use crate::features::dashboard::{EntryView, Event};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::{Date, Moment};

/// What happened lately, the latest first: visits, invitations, freezes.
#[component]
pub(super) fn Journal(journal: Vec<EntryView>, now: Moment) -> impl IntoView {
    let i18n = use_i18n();
    // The reader's clock, once the browser knows their time zone.
    let hydrated = use_hydrated();

    view! {
        <section class="card journal-card" aria-labelledby="journal-title">
            <header class="card-head">
                <h2 id="journal-title">{move || t_string!(i18n, admin.dashboard.journal.title)}</h2>
                <a class="more-link pencil" href=move || Page::AdminPresentations.path(i18n.get_locale())>
                    {move || t_string!(i18n, admin.dashboard.journal.see_all)}
                    <Icon icon=icondata_lu::LuArrowRight />
                </a>
            </header>
            {if journal.is_empty() {
                view! { <p class="card-body quiet">{move || t_string!(i18n, admin.dashboard.journal.empty)}</p> }
                    .into_any()
            } else {
                view! {
                    <ol class="journal">
                        {journal
                            .into_iter()
                            .map(|entry| {
                                let dot = match entry.event {
                                    Event::Read { latest: true, .. } => "dot now",
                                    Event::Read { .. } => "dot read",
                                    _ => "dot",
                                };
                                let event = entry.event;
                                view! {
                                    <li>
                                        <time datetime=entry.at.iso()>
                                            <b>
                                                {move || {
                                                    let shown = hydrated.get();
                                                    day(entry.at.shown(shown).day, now.shown(shown).day, i18n.get_locale())
                                                }}
                                            </b>
                                            {move || entry.at.shown(hydrated.get()).time()}
                                        </time>
                                        <p>
                                            <span class=dot></span>
                                            {move || told(&event, i18n.get_locale())}
                                        </p>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ol>
                }
                    .into_any()
            }}
        </section>
    }
}

/// « Auj. », « Hier », else the day briefly, on the reader's calendar.
fn day(day: Date, today: Date, locale: Locale) -> String {
    match today.epoch_days() - day.epoch_days() {
        0 => td_string!(locale, admin.dashboard.journal.today).to_owned(),
        1 => td_string!(locale, admin.dashboard.journal.yesterday).to_owned(),
        _ => short(day),
    }
}

fn told(event: &Event, locale: Locale) -> String {
    match event {
        Event::Read {
            recruiter, title, ..
        } => td_string!(
            locale,
            admin.dashboard.journal.read,
            name = recruiter,
            title = quoted(locale, title)
        )
        .to_string(),
        Event::Invited {
            recruiter,
            company: Some(company),
        } => td_string!(
            locale,
            admin.dashboard.journal.invited_company,
            name = recruiter,
            company = company
        )
        .to_string(),
        Event::Invited { recruiter, .. } => {
            td_string!(locale, admin.dashboard.journal.invited, name = recruiter).to_string()
        }
        Event::Frozen { title } => td_string!(
            locale,
            admin.dashboard.journal.frozen,
            title = quoted(locale, title)
        )
        .to_string(),
    }
}
