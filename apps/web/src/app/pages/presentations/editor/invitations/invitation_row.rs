use leptos::prelude::*;
use leptos::task::spawn_local;

use super::extend_form::ExtendForm;
use super::invitation_history::InvitationHistory;
use super::invitation_reading::InvitationReading;
use crate::app::routes::Detail;
use crate::features::invitations::{InvitationView, resend_invitation, revoke_invitation};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// What a button of the row does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Resend,
    Revoke,
}

fn state_label(locale: Locale, state: &str) -> &'static str {
    match state {
        "opened" => td_string!(locale, invitations.state.opened),
        "expired" => td_string!(locale, invitations.state.expired),
        "revoked" => td_string!(locale, invitations.state.revoked),
        _ => td_string!(locale, invitations.state.sent),
    }
}

/// One invitation: who, what happened, and what can be done about it.
#[component]
pub(super) fn InvitationRow(invitation: InvitationView, reload: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let live = invitation.is_live();
    let InvitationView {
        id,
        sent,
        recruiter,
        email,
        company,
        invited,
        expires,
        opened,
        views,
        last_view,
        recent,
        reading,
        state,
    } = invitation;
    let who = match &company {
        Some(company) => format!("{recruiter} · {company}"),
        None => recruiter.clone(),
    };
    let row = StoredValue::new((id, recruiter));
    let pending = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let extending = RwSignal::new(false);
    let act = move |action: Action| {
        pending.set(true);
        failed.set(false);
        let id = row.with_value(|(id, _)| id.clone());
        spawn_local(async move {
            let result = match action {
                Action::Resend => resend_invitation(id).await,
                Action::Revoke => revoke_invitation(id).await,
            };
            pending.set(false);
            failed.set(result.is_err());
            if result.is_ok() {
                reload.run(());
            }
        });
    };
    let busy = move || pending.get() || !hydrated.get();
    let state_class = format!("invitation-state is-{state}");

    view! {
        <li class="invitation" class:recent=recent>
            <div class="invitation-who">
                <strong>
                    {who}
                    {recent.then(|| view! { <b class="invitation-recent">{move || t_string!(i18n, invitations.recent)}</b> })}
                </strong>
                <span>{email}</span>
            </div>
            <span class=state_class>{move || state_label(i18n.get_locale(), &state)}</span>
            <InvitationHistory invited expires opened views last_view />
            <InvitationReading reading />
            <div class="invitation-actions">
                <a class="btn btn-line" href=move || Detail::Presentation.path(i18n.get_locale(), &sent)>
                    {move || t_string!(i18n, invitations.preview)}
                </a>
                {live.then(|| view! {
                    <button class="btn btn-line" type="button" disabled=busy on:click=move |_| act(Action::Resend)>
                        {move || t_string!(i18n, invitations.resend)}
                    </button>
                    <button class="btn btn-line danger" type="button" disabled=busy on:click=move |_| act(Action::Revoke)>
                        {move || t_string!(i18n, invitations.revoke)}
                    </button>
                })}
                <button
                    class="btn btn-line"
                    type="button"
                    aria-expanded=move || extending.get().to_string()
                    on:click=move |_| extending.update(|open| *open = !*open)
                >
                    {move || t_string!(i18n, invitations.extend)}
                </button>
            </div>
            <Show when=move || extending.get()>
                {move || row.with_value(|(id, recruiter)| view! {
                    <ExtendForm id=id.clone() recruiter=recruiter.clone() reload />
                })}
            </Show>
            <p class="failure" role="alert">
                {move || failed.get().then(|| t_string!(i18n, invitations.failed))}
            </p>
        </li>
    }
}
