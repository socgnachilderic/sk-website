use leptos::prelude::*;
use leptos_icons::Icon;

use super::todo_action::{Followup, TodoAction};
use crate::app::routes::{Detail, Page};
use crate::features::dashboard::TodoView;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::i18n::Date;

/// What deserves the owner's attention, the most pressing first, each with
/// the action that settles it.
#[component]
pub(super) fn Todo(todo: Vec<TodoView>) -> impl IntoView {
    let i18n = use_i18n();
    let count = todo.len();

    view! {
        <section class="card todo-card" aria-labelledby="todo-title">
            <header class="card-head">
                <h2 id="todo-title">{move || t_string!(i18n, admin.dashboard.todo.title)}</h2>
                <span class="card-note">
                    {move || t_string!(i18n, admin.dashboard.todo.count, count = count).to_string()}
                </span>
            </header>
            {if todo.is_empty() {
                view! { <p class="card-body quiet">{move || t_string!(i18n, admin.dashboard.todo.empty)}</p> }
                    .into_any()
            } else {
                view! {
                    <ul class="todo">
                        {todo.into_iter().map(|item| view! { <TodoItem item /> }).collect_view()}
                    </ul>
                }
                    .into_any()
            }}
        </section>
    }
}

/// One thing to do: a glyph, who or what it is about, since when, and the
/// action.
#[component]
fn TodoItem(item: TodoView) -> impl IntoView {
    let i18n = use_i18n();
    let (glyph, icon) = glyph(&item);
    let subject = subject(&item);
    let told = item.clone();
    let when = item.clone();

    view! {
        <li>
            <span class=format!("glyph {glyph}")>
                <Icon icon=icon />
            </span>
            <div>
                <p>
                    {subject.map(|subject| view! { <b>{subject(i18n.get_locale())}</b> })}
                    {move || rest(&told, i18n.get_locale())}
                </p>
                <span class="when">{move || when_of(&when, i18n.get_locale())}</span>
            </div>
            {action(item)}
        </li>
    }
}

fn glyph(item: &TodoView) -> (&'static str, icondata_core::Icon) {
    match item {
        TodoView::Reread { .. } => ("read", icondata_lu::LuEye),
        TodoView::Expiring { .. } => ("warn", icondata_lu::LuClock),
        TodoView::Unopened { .. } => ("", icondata_lu::LuMail),
        TodoView::NeverSent { .. } => ("", icondata_lu::LuSend),
        TodoView::Unstated => ("", icondata_lu::LuCalendarDays),
    }
}

/// Who or what the line is about, in bold at its start.
fn subject(item: &TodoView) -> Option<Box<dyn Fn(Locale) -> String + Send + Sync>> {
    match item.clone() {
        TodoView::Reread { recruiter, .. }
        | TodoView::Expiring { recruiter, .. }
        | TodoView::Unopened { recruiter, .. } => Some(Box::new(move |_| recruiter.clone())),
        TodoView::NeverSent { title, .. } => Some(Box::new(move |locale| quoted(locale, &title))),
        TodoView::Unstated => None,
    }
}

/// A title between the quotation marks of `locale`.
pub(super) fn quoted(locale: Locale, title: &str) -> String {
    td_string!(locale, admin.dashboard.quoted, title = title).to_string()
}

/// The sentence after the subject.
fn rest(item: &TodoView, locale: Locale) -> String {
    match item {
        TodoView::Reread { title, visits, .. } => td_string!(
            locale,
            admin.dashboard.todo.reread,
            title = quoted(locale, title),
            visits = visits
        )
        .to_string(),
        TodoView::Expiring {
            expires, days_left, ..
        } => td_string!(
            locale,
            admin.dashboard.todo.expiring,
            date = expires.written(locale),
            days = days_left
        )
        .to_string(),
        TodoView::Unopened { .. } => td_string!(locale, admin.dashboard.todo.unopened).to_owned(),
        TodoView::NeverSent { .. } => {
            td_string!(locale, admin.dashboard.todo.never_sent).to_owned()
        }
        TodoView::Unstated => td_string!(locale, admin.dashboard.todo.unstated).to_owned(),
    }
}

/// The small line under it: the company, then since when.
fn when_of(item: &TodoView, locale: Locale) -> String {
    let (company, since) = match item {
        TodoView::Reread { company, last, .. } => (
            company.as_deref(),
            td_string!(locale, admin.dashboard.todo.last_visit, date = short(*last)).to_string(),
        ),
        TodoView::Expiring { company, .. } => (company.as_deref(), String::new()),
        TodoView::Unopened {
            company, invited, ..
        } => (
            company.as_deref(),
            td_string!(locale, admin.dashboard.todo.invited, date = short(*invited)).to_string(),
        ),
        TodoView::NeverSent { .. } => (
            None,
            td_string!(locale, admin.dashboard.todo.draft).to_owned(),
        ),
        TodoView::Unstated => (
            None,
            td_string!(locale, admin.dashboard.todo.hidden).to_owned(),
        ),
    };
    [company.unwrap_or_default(), since.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// « 16.12 »: a day of the current season, briefly.
pub(super) fn short(day: Date) -> String {
    format!("{:02}.{:02}", day.day, day.month)
}

fn action(item: TodoView) -> AnyView {
    match item {
        TodoView::Reread { presentation, .. } => view! {
            <TodoLink to=move |locale| Detail::AdminPresentation.path(locale, &presentation) label=|locale| {
                td_string!(locale, admin.dashboard.todo.see_visits)
            } />
        }
        .into_any(),
        TodoView::NeverSent { presentation, .. } => view! {
            <TodoLink to=move |locale| Detail::AdminPresentation.path(locale, &presentation) label=|locale| {
                td_string!(locale, admin.dashboard.todo.open)
            } />
        }
        .into_any(),
        TodoView::Unstated => view! {
            <TodoLink to=|locale| Page::AdminAvailability.path(locale).to_owned() label=|locale| {
                td_string!(locale, admin.dashboard.todo.state)
            } />
        }
        .into_any(),
        TodoView::Expiring {
            invitation, expires, ..
        } => view! { <TodoAction followup=Followup::Extend { invitation, expires } /> }.into_any(),
        TodoView::Unopened { invitation, .. } => {
            view! { <TodoAction followup=Followup::Resend { invitation } /> }.into_any()
        }
    }
}

/// An action that only leads elsewhere.
#[component]
fn TodoLink(
    to: impl Fn(Locale) -> String + Send + Sync + 'static,
    label: fn(Locale) -> &'static str,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <a class="btn btn-sm btn-line" href=move || to(i18n.get_locale())>
            {move || label(i18n.get_locale())}
        </a>
    }
}
