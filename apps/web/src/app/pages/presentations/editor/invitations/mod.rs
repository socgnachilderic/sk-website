//! Who the presentation was sent to: inviting a recruiter freezes it as it
//! stands, then each invitation can be withdrawn, extended or sent again.

mod access_end;
mod extend_form;
mod invitation_history;
mod invitation_reading;
mod invitation_row;
mod invite_form;
mod text_field;

use leptos::prelude::*;

use self::invitation_row::InvitationRow;
use self::invite_form::InviteForm;
use crate::features::invitations::fetch_invitations;
use crate::i18n::{t_string, use_i18n};

/// The invitations panel of the editor.
#[component]
pub(super) fn InvitationsPanel(
    /// The presentation's id.
    presentation: String,
) -> impl IntoView {
    let i18n = use_i18n();
    let id = StoredValue::new(presentation);
    let invitations = Resource::new(
        move || i18n.get_locale(),
        move |lang| fetch_invitations(lang.code().to_owned(), id.get_value()),
    );
    let reload = Callback::new(move |()| invitations.refetch());

    view! {
        <section class="card invitations" aria-labelledby="invitations-heading">
            <header class="card-head">
                <h2 id="invitations-heading">{move || t_string!(i18n, invitations.heading)}</h2>
            </header>
            <div class="card-body">
            <p class="hint">{move || t_string!(i18n, invitations.body)}</p>
            <InviteForm presentation=id.get_value() reload />
            <Transition>
                {move || Suspend::new(async move {
                    let found = invitations.await.unwrap_or_default();
                    if found.is_empty() {
                        return view! {
                            <p class="hint">{move || t_string!(i18n, invitations.empty)}</p>
                        }
                            .into_any();
                    }
                    view! {
                        <ul class="invitation-list">
                            {found
                                .into_iter()
                                .map(|invitation| view! { <InvitationRow invitation reload /> })
                                .collect_view()}
                        </ul>
                    }
                        .into_any()
                })}
            </Transition>
            </div>
        </section>
    }
}
