use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::extend_form::ExtendForm;
use super::invitation_reading::InvitationReading;
use crate::app::routes::Detail;
use crate::features::invitations::{InvitationView, resend_invitation, revoke_invitation};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Dialog, Toaster};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::{Date, Moment};

/// What an invitation unfolds: each visit, what was read of each part,
/// and what can be done about the access. Withdrawing it waits for its
/// notification to end, so it can be taken back.
#[component]
pub(super) fn InvitationDetail(invitation: InvitationView, reload: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let live = invitation.is_live();
    let InvitationView {
        id,
        sent,
        recruiter,
        invited,
        visits,
        downloads,
        reading,
        ..
    } = invitation;
    let row = StoredValue::new((id, recruiter));
    let extending = RwSignal::new(false);
    let pending = RwSignal::new(false);
    let busy = move || pending.get() || !hydrated.get();
    let resend = move |_| {
        let locale = i18n.get_locale_untracked();
        let (id, name) = row.get_value();
        pending.set(true);
        spawn_local(async move {
            let result = resend_invitation(id).await;
            pending.set(false);
            match result {
                Ok(()) => {
                    toaster.say(td_string!(locale, invitations.resent, name = name).to_string());
                }
                Err(_) => toaster.fail(td_string!(locale, invitations.failed).to_owned()),
            }
        });
    };
    let revoke = move |_| {
        let locale = i18n.get_locale_untracked();
        let (id, name) = row.get_value();
        let act = move || {
            spawn_local(async move {
                if revoke_invitation(id).await.is_err() {
                    toaster.fail(td_string!(locale, invitations.failed).to_owned());
                }
                reload.run(());
            });
        };
        toaster.defer(
            td_string!(locale, invitations.revoked, name = name).to_string(),
            act,
            || {},
        );
    };

    view! {
        <div class="inner">
            <Visits visits downloads invited />
            <InvitationReading reading />
            <div class="detail-actions">
                <a class="btn btn-sm btn-line" href=move || Detail::Presentation.path(i18n.get_locale(), &sent)>
                    <Icon icon=icondata_lu::LuEye />
                    {move || t_string!(i18n, invitations.preview)}
                </a>
                {live.then(|| view! {
                    <button class="btn btn-sm btn-line" type="button" disabled=busy on:click=resend>
                        <Icon icon=icondata_lu::LuRotateCw />
                        {move || t_string!(i18n, invitations.resend)}
                    </button>
                })}
                <button
                    class="btn btn-sm btn-line"
                    type="button"
                    aria-haspopup="dialog"
                    on:click=move |_| extending.set(true)
                >
                    <Icon icon=icondata_lu::LuCalendarPlus />
                    {move || t_string!(i18n, invitations.extend)}
                </button>
                {live.then(|| view! {
                    <button class="btn btn-sm btn-line danger" type="button" disabled=busy on:click=revoke>
                        <Icon icon=icondata_lu::LuBan />
                        {move || t_string!(i18n, invitations.revoke)}
                    </button>
                })}
            </div>
            <Dialog
                open=extending
                id=row.with_value(|(id, _)| format!("extend-dialog-{id}"))
                title=Signal::derive(move || t_string!(i18n, invitations.extend_title).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
            >
                {move || row.with_value(|(id, recruiter)| view! {
                    <ExtendForm
                        id=id.clone()
                        recruiter=recruiter.clone()
                        reload
                        close=Callback::new(move |()| extending.set(false))
                    />
                })}
            </Dialog>
        </div>
    }
}

/// Each visit of the recruiter, the latest first; before the first one,
/// how long the link they were sent still works.
#[component]
fn Visits(visits: Vec<Moment>, downloads: Vec<Moment>, invited: Date) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let now = Moment::now();
    let count = visits.len();
    // Visits and downloads in one history, the latest first.
    let mut history: Vec<(Moment, bool)> = visits
        .into_iter()
        .map(|at| (at, false))
        .chain(downloads.into_iter().map(|at| (at, true)))
        .collect();
    history.sort_by_key(|(at, _)| std::cmp::Reverse(at.iso()));
    let list = if history.is_empty() {
        view! {
            <p class="hint">
                {move || {
                    let locale = i18n.get_locale();
                    td_string!(locale, invitations.link_still, date = invited.written(locale)).to_string()
                }}
            </p>
        }
        .into_any()
    } else {
        view! {
            <ul class="visits">
                {history
                    .into_iter()
                    .map(|(at, downloaded)| view! {
                        <li class:download=downloaded>
                            <time datetime=at.iso()>
                                {move || {
                                    let clock = at.shown(hydrated.get());
                                    let today = now.shown(hydrated.get()).day;
                                    format!("{} · {}", clock.day.relative(today, i18n.get_locale()), clock.time())
                                }}
                            </time>
                            {downloaded.then(|| view! {
                                <span class="t-mono">{move || t_string!(i18n, invitations.downloaded)}</span>
                            })}
                        </li>
                    })
                    .collect_view()}
            </ul>
        }
        .into_any()
    };
    view! {
        <div class="visits-block">
            <span class="caps">
                {move || td_string!(i18n.get_locale(), invitations.visits_count, count = count).to_string()}
            </span>
            {list}
        </div>
    }
}
