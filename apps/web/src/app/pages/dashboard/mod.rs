//! `/{lang}/admin`: the owner's dashboard, the first page of the workshop:
//! where the applications stand, what to do next, what happened lately and
//! what the public site shows.

mod audience;
mod circuit;
mod journal;
mod reads;
mod site_card;
mod todo;
mod todo_action;

use leptos::prelude::*;

use self::audience::{Audience, TrafficReading};
use self::circuit::Circuit;
use self::journal::Journal;
use self::reads::Reads;
use self::site_card::SiteCard;
use self::todo::Todo;
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Page;
use crate::features::dashboard::{DashboardView, TodoView, fetch_dashboard};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::PageHead;
use crate::shared::hydration::use_hydrated;

#[component]
pub(crate) fn DashboardPage() -> impl IntoView {
    let i18n = use_i18n();
    let dashboard = Resource::new(move || i18n.get_locale(), fetch_dashboard);
    let reading = TrafficReading::new();

    view! {
        <Workshop
            section=Section::Dashboard
            title=|locale, name| td_string!(locale, admin.dashboard.title, name = name).to_string()
            wide=true
        >
            <Transition fallback=|| view! { <Greeting news=None /> }>
                {move || Suspend::new(async move {
                    match dashboard.await {
                        Ok(board) => view! { <Board board reading /> }.into_any(),
                        Err(_) => {
                            view! {
                                <Greeting news=None />
                                <p class="card empty-card" role="alert">
                                    {move || t_string!(i18n, admin.dashboard.failed)}
                                </p>
                            }
                                .into_any()
                        }
                    }
                })}
            </Transition>
        </Workshop>
    }
}

/// The page once its data is read: the greeting with the news of the day,
/// then the cards.
#[component]
fn Board(board: DashboardView, reading: TrafficReading) -> impl IntoView {
    let news = Some(board.clone());

    view! {
        <Greeting news />
        <div class="board">
            <Circuit circuit=board.circuit />
            <Todo todo=board.todo />
            <Journal journal=board.journal now=board.now />
        </div>
        <Audience reading visits=board.visits now=board.now />
        <div class="board">
            <Reads reads=board.reads />
            <SiteCard site=board.site />
        </div>
    }
}

/// The page's heading: the owner's first name, the day and its news, then
/// the main actions.
#[component]
fn Greeting(news: Option<DashboardView>) -> impl IntoView {
    let i18n = use_i18n();
    let first_name = use_context::<OwnerIdentity>()
        .map(|owner| owner.first_name)
        .unwrap_or_default();
    let title = Signal::derive(move || {
        format!("{} {first_name}", t_string!(i18n, admin.dashboard.greeting))
    });
    let hydrated = use_hydrated();
    let told = Signal::derive(move || {
        let locale = i18n.get_locale();
        let shown = hydrated.get();
        news.as_ref()
            .map_or_else(String::new, |board| lead(board, locale, shown))
    });

    view! {
        <PageHead title told>
            <a class="btn btn-line" href=move || Page::AdminAvailability.path(i18n.get_locale())>
                {move || t_string!(i18n, admin.dashboard.declare_availability)}
            </a>
            <a class="btn" href=move || Page::AdminPresentations.path(i18n.get_locale())>
                {move || t_string!(i18n, admin.dashboard.new_presentation)}
            </a>
        </PageHead>
    }
}

/// « 19 décembre 2026. Ada Martin a relu « Backend chez Acme ». »: the day,
/// then the most telling news.
fn lead(board: &DashboardView, locale: Locale, hydrated: bool) -> String {
    let news = board
        .todo
        .iter()
        .find_map(|todo| match todo {
            TodoView::Request { person, .. } => {
                Some(td_string!(locale, admin.dashboard.lead_request, name = person).to_string())
            }
            TodoView::Messages { organisation, .. } => Some(
                td_string!(locale, admin.dashboard.lead_messages, name = organisation).to_string(),
            ),
            TodoView::Reported { .. } | TodoView::Comments { .. } => {
                Some(td_string!(locale, admin.dashboard.lead_comments).to_owned())
            }
            TodoView::Reread {
                recruiter, title, ..
            } => Some(
                td_string!(
                    locale,
                    admin.dashboard.lead_reread,
                    name = recruiter,
                    title = title
                )
                .to_string(),
            ),
            TodoView::Expiring {
                recruiter, expires, ..
            } => Some(
                td_string!(
                    locale,
                    admin.dashboard.lead_expiring,
                    name = recruiter,
                    date = expires.written(locale)
                )
                .to_string(),
            ),
            _ => None,
        })
        .unwrap_or_else(|| {
            if board.circuit.composed == 0 {
                td_string!(locale, admin.dashboard.lead_start).to_owned()
            } else {
                td_string!(locale, admin.dashboard.lead_calm).to_owned()
            }
        });
    format!("{}. {news}", board.now.shown(hydrated).day.written(locale))
}
