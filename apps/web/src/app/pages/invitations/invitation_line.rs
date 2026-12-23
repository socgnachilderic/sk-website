use leptos::prelude::*;
use leptos_icons::Icon;

use super::access_rule::{AccessRule, Rule};
use super::invitation_detail::InvitationDetail;
use crate::app::pages::lists::{PickRow, Selection};
use crate::app::routes::Detail;
use crate::features::invitations::InvitationView;
use crate::i18n::{Locale, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::{Date, Moment};

/// An access that ends within this many days is about to end.
const ENDING_DAYS: i64 = 7;

/// The state of an invitation, as its pill says it: its class and words.
fn state_of(invitation: &InvitationView, today: Date, locale: Locale) -> (&'static str, String) {
    let left = invitation.expires.epoch_days() - today.epoch_days();

    match invitation.state.as_str() {
        "revoked" => (
            "ended",
            td_string!(locale, invitations.state.revoked).to_owned(),
        ),
        "expired" => (
            "ended",
            td_string!(locale, invitations.state.expired).to_owned(),
        ),
        _ if left <= ENDING_DAYS => (
            "warn",
            td_string!(locale, invitations.state.ending, days = left.max(0)).to_string(),
        ),
        _ if invitation.visits.len() > 1 => (
            "read",
            td_string!(locale, invitations.state.reread).to_owned(),
        ),
        _ if !invitation.visits.is_empty() => (
            "read",
            td_string!(locale, invitations.state.opened).to_owned(),
        ),
        _ => ("", td_string!(locale, invitations.state.sent).to_owned()),
    }
}

/// One invitation: a row with who, what, its state and the rule of its
/// access, and below it the detail it unfolds.
#[component]
pub(super) fn InvitationLine(
    invitation: InvitationView,
    /// The rows ticked: only those still running can be.
    selection: Selection,
    /// The invitation unfolded, if any.
    open: RwSignal<Option<String>>,
    reload: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let id = invitation.id.clone();
    let detail = format!("invitation-{id}");
    let is_open = {
        let id = id.clone();
        Memo::new(move |_| open.with(|open| open.as_ref() == Some(&id)))
    };
    let toggle = move |_| {
        open.update(|open| {
            *open = if open.as_ref() == Some(&id) {
                None
            } else {
                Some(id.clone())
            };
        });
    };
    let today = move || Moment::now().shown(hydrated.get()).day;
    let live = invitation.is_live();
    let stored = StoredValue::new(invitation.clone());
    let rule = move || {
        stored.with_value(|line| {
            let read: Vec<Date> = line
                .visits
                .iter()
                .map(|at| at.shown(hydrated.get()).day)
                .collect();
            Rule::of(line.invited, line.expires, today(), &read)
        })
    };
    let ending = move || {
        live && stored
            .with_value(|line| line.expires.epoch_days() - today().epoch_days() <= ENDING_DAYS)
    };
    let InvitationView {
        presentation,
        label,
        recruiter,
        email,
        company,
        invited,
        expires,
        visits,
        recent,
        ..
    } = invitation;
    let who = company.map_or_else(|| email.clone(), |company| format!("{company} · {email}"));
    let count = visits.len();

    view! {
        <tbody class="invitation-group" class:open=move || is_open.get() class:recent=recent>
            <tr class="invitation-row">
                {if live {
                    view! { <PickRow selection id=stored.with_value(|line| line.id.clone()) name=stored.with_value(|line| line.recruiter.clone()) /> }.into_any()
                } else {
                    view! { <td class="pick"></td> }.into_any()
                }}
                <td class="hide-sm expand-cell">
                    <button
                        class="ghost expand"
                        type="button"
                        aria-expanded=move || is_open.get().to_string()
                        aria-controls=detail.clone()
                        aria-label=move || td_string!(i18n.get_locale(), invitations.unfold, name = &recruiter).to_string()
                        on:click=toggle.clone()
                    >
                        <Icon icon=icondata_lu::LuChevronRight />
                    </button>
                </td>
                <td class="lead">
                    <button class="t-title as-link" type="button" aria-expanded=move || is_open.get().to_string() aria-controls=detail.clone() on:click=toggle>
                        {stored.with_value(|line| line.recruiter.clone())}
                    </button>
                    <span class="t-sub">{who}</span>
                </td>
                <SentCell presentation label invited />
                <td>
                    {move || stored.with_value(|line| {
                        let (class, words) = state_of(line, today(), i18n.get_locale());
                        view! { <span class=format!("pill {class}")>{words}</span> }
                    })}
                </td>
                <td>
                    <AccessCell rule=Signal::derive(rule) live ending=Signal::derive(ending) expires count />
                </td>
            </tr>
            <tr class="invitation-detail" id=format!("invitation-{}", stored.with_value(|line| line.id.clone()))>
                <td colspan="6">
                    <div class="fold" inert=move || !is_open.get()>
                        <div>
                            <InvitationDetail invitation=stored.get_value() reload />
                        </div>
                    </div>
                </td>
            </tr>
        </tbody>
    }
}

/// The rule of an access and, beside it, the day it is at and its end; or,
/// once over, how often it was read.
#[component]
fn AccessCell(
    rule: Signal<Rule>,
    live: bool,
    ending: Signal<bool>,
    expires: Date,
    /// Visits of the recruiter.
    count: usize,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="access-cell">
            {move || view! { <AccessRule rule=rule.get() live ending=ending.get() /> }}
            <span class="t-mono">
                {move || {
                    let locale = i18n.get_locale();

                    if live {
                        let Rule { elapsed, span, .. } = rule.get();
                        view! {
                            <b class:warn=ending>{td_string!(locale, invitations.day_of, day = elapsed, span = span).to_string()}</b>
                            <span>{td_string!(locale, invitations.until_short, date = expires.short()).to_string()}</span>
                        }
                            .into_any()
                    } else {
                        view! {
                            <b>{td_string!(locale, invitations.visits_count, count = count).to_string()}</b>
                            <span>{td_string!(locale, invitations.ended_on, date = expires.short()).to_string()}</span>
                        }
                            .into_any()
                    }
                }}
            </span>
        </div>
    }
}

/// What was sent, linked to the presentation while it still exists, and
/// when.
#[component]
fn SentCell(presentation: Option<String>, label: String, invited: Date) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <td>
            {match presentation {
                Some(presentation) => view! {
                    <a class="pencil sent-title" href=move || Detail::AdminPresentation.path(i18n.get_locale(), &presentation)>{label}</a>
                }.into_any(),
                None => view! { <span class="sent-title">{label}</span> }.into_any(),
            }}
            <span class="t-mono t-block">
                {move || td_string!(i18n.get_locale(), invitations.sent_on, date = invited.short()).to_string()}
            </span>
        </td>
    }
}
