use leptos::prelude::*;

use crate::features::invitations::{extend_invitation, resend_invitation};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Date;

/// Days an access is extended by from the dashboard.
const EXTENSION: i64 = 30;

/// What the dashboard can settle in place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Followup {
    /// Gives thirty more days from the end of the access.
    Extend { invitation: String, expires: Date },
    /// Sends the invitation again, with a new link.
    Resend { invitation: String },
}

impl Followup {
    fn extended_until(&self) -> Option<Date> {
        match self {
            Self::Extend { expires, .. } => {
                Some(Date::from_epoch_days(expires.epoch_days() + EXTENSION))
            }
            Self::Resend { .. } => None,
        }
    }
}

/// A button that settles a line of « À faire », then says it was done in its
/// place.
#[component]
pub(super) fn TodoAction(followup: Followup) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let until = followup.extended_until();
    let act = Action::new(move |followup: &Followup| {
        let followup = followup.clone();
        async move {
            match followup {
                Followup::Extend {
                    invitation,
                    expires,
                } => {
                    let until = Date::from_epoch_days(expires.epoch_days() + EXTENSION);
                    extend_invitation(invitation, until.iso()).await
                }
                Followup::Resend { invitation } => resend_invitation(invitation).await,
            }
        }
    });
    let label = followup.clone();

    view! {
        {move || match act.value().get() {
            Some(Ok(())) => {
                view! {
                    <p class="done" role="status">
                        {move || match until {
                            Some(until) => {
                                td_string!(i18n.get_locale(), admin.dashboard.todo.extended, date = until.written(i18n.get_locale()))
                                    .to_string()
                            }
                            None => t_string!(i18n, admin.dashboard.todo.resent).to_owned(),
                        }}
                    </p>
                }
                    .into_any()
            }
            failed => {
                let followup = label.clone();
                let again = followup.clone();
                view! {
                    <div class="todo-act">
                        <button
                            class="btn btn-sm btn-line"
                            type="button"
                            disabled=move || !hydrated.get() || act.pending().get()
                            on:click=move |_| {
                                act.dispatch(again.clone());
                            }
                        >
                            {move || match followup {
                                Followup::Extend { .. } => t_string!(i18n, admin.dashboard.todo.extend),
                                Followup::Resend { .. } => t_string!(i18n, admin.dashboard.todo.resend),
                            }}
                        </button>
                        {failed
                            .is_some()
                            .then(|| {
                                view! {
                                    <span class="failure" role="alert">
                                        {move || t_string!(i18n, admin.dashboard.todo.action_failed)}
                                    </span>
                                }
                            })}
                    </div>
                }
                    .into_any()
            }
        }}
    }
}
