use leptos::prelude::*;
use leptos::task::spawn_local;

use super::access_end::AccessEnd;
use super::text_field::TextField;
use crate::features::invitations::invite_recruiter;
use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// What came of an invitation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Sent,
    Owner,
    Delivery,
    Failed,
}

/// Inviting a recruiter: who they are, and until when they may read.
#[component]
pub(super) fn InviteForm(presentation: String, reload: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let presentation = StoredValue::new(presentation);
    let first_name = RwSignal::new(String::new());
    let last_name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let company = RwSignal::new(String::new());
    let until = RwSignal::new(None);
    let pending = RwSignal::new(false);
    let outcome = RwSignal::new(None::<Outcome>);

    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        pending.set(true);
        outcome.set(None);
        let named = company.get_untracked();
        let invitation = invite_recruiter(
            presentation.get_value(),
            first_name.get_untracked(),
            last_name.get_untracked(),
            email.get_untracked(),
            (!named.trim().is_empty()).then_some(named),
            until
                .get_untracked()
                .map(|day: crate::shared::i18n::Date| day.iso()),
        );
        spawn_local(async move {
            let result = invitation.await;
            pending.set(false);
            outcome.set(Some(match &result {
                Ok(()) => Outcome::Sent,
                Err(error) if error.to_string().ends_with("owner") => Outcome::Owner,
                Err(error) if error.to_string().ends_with("delivery") => Outcome::Delivery,
                Err(_) => Outcome::Failed,
            }));
            // A recorded invitation shows even when its email did not leave.
            if !matches!(
                outcome.get_untracked(),
                Some(Outcome::Failed | Outcome::Owner)
            ) {
                first_name.set(String::new());
                last_name.set(String::new());
                email.set(String::new());
                company.set(String::new());
                reload.run(());
            }
        });
    };
    view! {
        <form class="invite-form" on:submit=submit>
            <TextField
                id="invite-first-name"
                label=move || t_string!(i18n, invitations.first_name)
                value=first_name
                required=true
            />
            <TextField
                id="invite-last-name"
                label=move || t_string!(i18n, invitations.last_name)
                value=last_name
                required=true
            />
            <TextField
                id="invite-email"
                label=move || t_string!(i18n, invitations.email)
                value=email
                kind="email"
                required=true
            />
            <TextField id="invite-company" label=move || t_string!(i18n, invitations.company) value=company />
            <div class="field">
                <label for="invite-until">{move || t_string!(i18n, invitations.until)}</label>
                <AccessEnd id="invite-until" value=until />
                <p class="hint">{move || t_string!(i18n, invitations.until_hint)}</p>
            </div>
            <div class="invite-send">
                <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get()>
                    {move || t_string!(i18n, invitations.invite)}
                </button>
                <p class="done" role="status">
                    {move || (outcome.get() == Some(Outcome::Sent)).then(|| t_string!(i18n, invitations.invited))}
                </p>
                <p class="failure" role="alert">
                    {move || match outcome.get() {
                        Some(Outcome::Owner) => Some(t_string!(i18n, invitations.owner)),
                        Some(Outcome::Delivery) => Some(t_string!(i18n, invitations.delivery)),
                        Some(Outcome::Failed) => Some(t_string!(i18n, invitations.failed)),
                        _ => None,
                    }}
                </p>
            </div>
        </form>
    }
}
